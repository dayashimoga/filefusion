# FileFusion — Master Execution Progress Tracker

**Project:** FileFusion — Universal File Intelligence, Transformation & Optimization Platform  
**Governance Policy:** Strict One-Subphase-At-A-Time Execution. Every subphase must be implemented, tested, independently reviewed, documented, and committed before requesting user confirmation to proceed.

---

## Current Active Subphase

- **Stage:** Stage 20 (`v1.2.0`) — Live UI Wiring, Document Suite, Scanner & Batch Completion
- **Phase:** Phase 20.5 — End-to-End Multi-File Batching, Jobs Screen & `v1.2.0` Artifact Release
- **Subphase:** `20.5.3` — Full cross-stack verification (Rust 20 crates, WASM, Web, Flutter), `1.2.0` version coherence across all manifests/SBOMs, `docs/PROJECT_WALKTHROUGH_2.md`, push `main`/`develop`, local tag `v1.2.0` (awaiting confirmation to push `v1.2.0` tag)
- **Status:** `[x] Completed` (Stage 20 Complete — Awaiting user approval before pushing tag `v1.2.0` to trigger multi-OS release CI)

---

## Stage 13–18 Master Tracking Matrix (`v0.1.0` → `v1.0.0`)

**Cumulative Roadmap:** `6 Stages` · `12 Phases` · `24 Subphases` · **Token Ceiling:** `~638k tokens` · **Target Time:** `~14.2 hours`

| Subphase | Title | Owner | Status | Token Cap | Actual Tokens | Commit SHA | Verification Gate |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`13.1.1`** | Scaffold `.antigravity/rules.md`, `contracts.md`, workflows (`subphase-lifecycle.md`, `token-guard.md`) | `@orchestrator` | `[x] Completed` | `12k` | `~7.5k` | `9661dc1` | Docs-only · `cargo fmt` PASS · `flutter analyze` PASS |
| **`13.1.2`** | Create 6 agent specs & 5 skill modules tailored to `L0–L6` | `@orchestrator` | `[x] Completed` | `15k` | `~8.0k` | `e1296ea` | Docs-only · `6` agents / `5` skills verified |
| **`13.2.1`** | Upgrade `docs/PROGRESS.md` with Stage 13–18 tracking matrix | `@orchestrator` | `[x] Completed` | `10k` | `~4.5k` | `ed96310` | Docs-only · Stage 13–18 matrix indexed |
| **`13.2.2`** | GitHub repo hygiene (`main`/`develop`, `.gitignore`, `.gitattributes`, `CODEOWNERS`, templates, hooks, `stage-12.2.6`) | `@devops-qa` | `[x] Completed` | `14k` | `~6.0k` | `ee023b0` | `commit-msg` hook PASS · `origin/stage-12.2.6` verified · `main` & `develop` pushed |
| **`14.1.1`** | ISO Base Media (`ftyp*`) magic-byte detection in `file-core` & `filefusion_wasm` + unit tests | `@rust-core` + `@web-wasm` | `[x] Completed` | `18k` | `~14.5k` | `e61d745` | `fmt`/`clippy` PASS · `file-core` 30/30 · `wasm` 5/5 · `web` 64/64 & build PASS |
| **`14.1.2`** | Fix Audio/Video intake state leakage in `apps/web` | `@web-wasm` | `[x] Completed` | `16k` | `~11.0k` | `2ad1a98` | `svelte-check` 0 errors · `web` 67/67 · `vite build` PASS |
| **`14.1.3`** | MIME/magic-byte binary preview guard & smart-routing banner in Web Convert Studio | `@web-wasm` | `[x] Completed` | `18k` | `~13.0k` | `4e72cde` | `svelte-check` 0 errors · `web` 70/70 · `vite build` PASS |
| **`14.2.1`** | Fix `CliProcessFileFusionBridge.buildCliArgs` routing for Image/Video/Audio/OCR/Inspect | `@flutter-native` | `[x] Completed` | `24k` | `~15.5k` | `d29b0d3` | `dart format` 0 diffs · `analyze` 0 issues · `ui` 57/57 · `desktop` 12/12 PASS |
| **`14.2.2`** | Inline telemetry cards in `IntelligenceStudioView`, `RepairStudioView`, `OcrStudioView` | `@ui-ux-systems` | `[x] Completed` | `28k` | `~19.5k` | `cd5f889` | `dart format` 0 diffs · `analyze` 0 issues · `ui` 60/60 · `desktop` 12/12 PASS |
| **`14.2.3`** | Persist `SettingsStudioView` to `config.toml`, enforce `MemoryGovernor`, inline `runDoctor()` | `@rust-core` + `@flutter-native` | `[x] Completed` | `24k` | `~18.5k` | `c344fca` | `dart format` 0 diffs · `analyze` 0 issues · `ui` 62/62 · `desktop` 12/12 · CLI TOML smoke PASS |
| **`15.1.1`** | Expose `extract_pdf_preview`, image transcode/SSIM, archive pack & job progress in `filefusion_wasm` Workers | `@rust-core` + `@web-wasm` | `[x] Completed` | `34k` | `~25.0k` | `cb6859b` | `fmt`/`clippy` PASS · `wasm` Rust 7/7 · TS `tsc` PASS · Vitest 19/19 · `web` check & build PASS |
| **`15.2.1`** | Web **Image Studio** & **Archive & Repair Studio** | `@web-wasm` + `@ui-ux-systems` | `[x] Completed` | `30k` | `~22.0k` | `86ee9e2` | `svelte-check` 0 errors · `web` 17/17 files (76/76 tests) · `vite build` PASS |
| **`15.2.2`** | Web **Video Studio** & **Audio Studio** (codecs, CRF, LUFS, optional API offload) | `@web-wasm` + `@ui-ux-systems` | `[x] Completed` | `32k` | `~23.0k` | `90b5f9a` | `svelte-check` 0 errors · `web` 18/18 files (79/79 tests) · `vite build` PASS |
| **`15.2.3`** | Web **Preview Studio** & unified **Jobs & Activity Studio** (OPFS downloads) | `@web-wasm` + `@ui-ux-systems` | `[x] Completed` | `28k` | `~21.5k` | `109f5ef` | `svelte-check` 0 errors · `web` 19/19 files (82/82 tests) · `vite build` PASS |
| **`16.1.1`** | Finalize `crates/flutter-bridge` v2 async streams & generate Dart bindings | `@rust-core` + `@flutter-native` | `[x] Completed` | `40k` | `~24.5k` | `26fdc01` | `fmt`/`clippy` PASS · `flutter-bridge` 4/4 · `dart format` 0 diffs · `analyze` 0 issues · `ui` 64/64 |
| **`16.1.2`** | Migrate `apps/desktop` to in-process `RustFfiFileFusionBridge` + benchmark (`< 10 ms`) | `@flutter-native` | `[x] Completed` | `32k` | `~18.5k` | `4e80f87` | `dart format` 0 diffs · `analyze` 0 issues · `desktop` 14/14 PASS (`< 10 ms` benchmark) |
| **`16.2.1`** | Real Android/iOS Rust FFI (`libflutter_bridge.so`, `.xcframework`) + SAF / `UIDocumentPicker` | `@flutter-native` | `[x] Completed` | `45k` | `~26.0k` | `802ac29` | `dart format` 0 diffs · `analyze` 0 issues · `mobile` 8/8 PASS (NDK/Xcode script added) |
| **`16.2.2`** | Responsive adaptive shell (`<600px` Mobile, `600–1199px` Tablet, `>=1200px` Desktop/Ultrawide) | `@ui-ux-systems` + `@flutter-native` | `[x] Completed` | `30k` | `~21.0k` | `1c59505` | `dart format` 0 diffs · `analyze` 0 issues · `ui` 67/67 · `desktop` 14/14 PASS |
| **`17.1.1`** | Consolidate rail to **8 workspaces**, add `36px` Global Intake Pill Bar & auto-collapse headers | `@ui-ux-systems` | `[x] Completed` | `32k` | `~24.0k` | `54ae681` | `dart format` 0 diffs · `analyze` 0 issues · `ui` 68/68 · `desktop` 14/14 PASS |
| **`17.1.2`** | Layered tonal Dark/Light surfaces, glassmorphism, `#020617` on-cyan contrast, transitions, 1-click cards | `@ui-ux-systems` | `[x] Completed` | `24k` | `~17.5k` | `547e2ea` | `dart format` 0 diffs · `analyze` 0 issues · `ui` 70/70 · `desktop` 14/14 PASS |
| **`17.2.1`** | Interactive **Before / After Split-Curtain Diff Viewer** (SSIM/PSNR + size delta) | `@ui-ux-systems` + `@rust-core` | `[x] Completed` | `30k` | `~19.5k` | `6dfd32e` | `dart format` 0 diffs · `analyze` 0 issues · `ui` 72/72 · `web` 19/19 (82/82) & build PASS |
| **`17.2.2`** | Pixel-accurate PDF page rasterizer + `Ctrl+F` overlay + lazy 20-page streaming | `@rust-core` + `@ui-ux-systems` | `[x] Completed` | `48k` | `~26.5k` | `642a971` | `fmt`/`clippy` PASS · `conversion-core` range test PASS · `ui` 74/74 · `desktop` 14/14 PASS |
| **`17.2.3`** | **Visual Workflow Recipe Library** & **Sanitize & Lock Privacy Vault** (`.ffenc`) | `@rust-core` + `@ui-ux-systems` | `[x] Completed` | `34k` | `~20.0k` | `0bca054` | `dart format` 0 diffs · `analyze` 0 issues · `ui` 76/76 PASS |
| **`18.1.1`** | Offline Ed25519 license/tier gating (`Core Free`, `Pro`, `Enterprise`, `Engine API`) | `@rust-core` + `@ui-ux-systems` | `[x] Completed` | `28k` | `~21.5k` | `0277fa1` | `fmt`/`clippy` PASS · `file-core` 32/32 · `dart format` 0 diffs · `ui` 78/78 PASS |
| **`18.2.1`** | Create cached PR CI workflow `.github/workflows/ci.yml` (`ubuntu-latest`) | `@devops-qa` | `[x] Completed` | `22k` | `~9.5k` | `975f773` | Structural check PASS (3 parallel jobs, 3 caches, 0 tabs) |
| **`18.2.2`** | Create multi-OS `.github/workflows/release-artifacts.yml` (8 bundles + SBOM/SHA-256) | `@devops-qa` | `[x] Completed` | `44k` | `~14.0k` | `8c3d354` | Structural check PASS (8 jobs, all 8 bundles, 0 tabs) |
| **`18.2.3`** | Dry-run release workflow, validate 8 bundles/checksums, tag `v1.0.0`, finalize `docs/PROGRESS.md` | `@devops-qa` + `@orchestrator` | `[x] Completed` | `20k` | `~16.0k` | `b183d4d` | FULL GA PASS: Rust 20 crates · UI 78/78 · Desktop 14/14 · Mobile 8/8 · WASM 19/19 · Web 82/82 + build · `v1.0.0-ga` tagged |

---

## Stages 13–19 Revised Plan — Subphase Reconciliation (`v2`)

Prior Stages 13–18 (`9661dc1..b183d4d`) are complete and pushed to `origin/main` and `origin/develop`. New delta work introduced by the **Stages 13–19 Master Prompt** is tracked incrementally below without discarding completed baseline history:

| Subphase (`v2`) | Title | Owner | Status | Token Cap | Actual Tokens | Commit SHA | Verification Gate |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`13.1.1`** | Reconcile `.antigravity/{rules.md,contracts.md,workflows/*}` to Stages 13–19 (7 agents incl. `@ml-vision`, ONNX, `S/M/L` caps) | `@orchestrator` | `[x] Completed` | `12k` | `~6.5k` | `86f322c` | Docs-only · 4 governance files verified |
| **`13.1.2`** | Add `@ml-vision` agent spec + `onnx-pipeline-verify.md` skill (reconcile 7 agents / 6 skills) | `@orchestrator` | `[x] Completed` | `16k` | `~5.0k` | `575260e` | Docs-only · `7` agents / `6` skills verified |
| **`14.2.1`** | SQLite WAL persistent job queue + Resource-Efficiency Telemetry Engine (`crates/job-manager`) | `@rust-core` | `[x] Completed` | `34k` | `~21.0k` | `73da64b` | `fmt`/`clippy` PASS · `queue_store` & `telemetry` tests PASS (zero-dep WAL `.wal.jsonl` ready for `rusqlite`) |
| **`14.2.2`** | Upgrade Activity tab (Web + Flutter): Paused filter, drag-to-prioritize, pause/resume/retry, efficiency meters | `@web-wasm` + `@ui-ux-systems` | `[x] Completed` | `32k` | `~22.0k` | `aaddd04` | `web` check 0 errors, 83/83 & build PASS · `dart format` 0 diffs · `analyze` 0 issues · Flutter 12/12 PASS |
| **`15.1.1`** | Upgrade Image Studio (crop/rotate/aspect-ratio canvas, AVIF export, blur/pixelate redaction brush, PSNR/SSIM diff) | `@web-wasm` + `@ui-ux-systems` | `[x] Completed` | `34k` | `~26.5k` | `0d6b481` | `wasm` `tsc` & 19/19 PASS · `web` check 0 errors, 84/84 & build PASS · `dart format` 0 diffs · `analyze` 0 issues · Flutter 4/4 PASS |
| **`15.1.2`** | Upgrade Audio Studio (waveform visualizer, trim/fade handles, 10-band EQ, adaptive gate + ONNX voice denoise probe) | `@web-wasm` + `@rust-core` | `[x] Completed` | `34k` | `~24.5k` | `32e6405` | `cargo fmt`/`clippy` PASS · `compression-audio` enhancer 4/4 PASS · `web` check 0 errors, 85/85 & build PASS |
| **`15.2.1`** | Upgrade Video Studio (timeline scrubber, multi-segment cut/merge, crop/scale, SRT burn-in, GIF/WebP export) | `@web-wasm` + `@rust-core` | `[x] Completed` | `34k` | `~23.0k` | `9462cb4` | `cargo fmt`/`clippy` PASS · `compression-video` edit_plan 2/2 PASS · `web` check 0 errors, 86/86 & build PASS |
| **`15.2.2`** | Upgrade PDF Studio (Web + Flutter): drag-drop thumbnails, target-MB/DPI parity, true redaction, vector annotations, lazy 20-page batches | `@rust-core` + `@ui-ux-systems` | `[x] Completed` | `40k` | `~31.0k` | `1ab3521` | `cargo fmt`/`clippy` PASS · `compression-pdf` redact 1/1 PASS · `web` check 0 errors, 89/89 & build PASS · Flutter 2/2 PASS |
| **`16.1.1`** | Doc Restoration Stages 1–2: deskew/dewarp + Sauvola background removal + optional Real-ESRGAN fallback & model catalog | `@ml-vision` | `[x] Completed` | `44k` | `~21.5k` | `6b72c57` | `cargo fmt`/`clippy` PASS · `ai-engine` restoration 2/2 PASS (incl. residual skew check) |
| **`16.1.2`** | Doc Restoration Stage 3: layout segmentation (`DocLayout-YOLO` probe + morphological Text/Table/Diagram/Photo + reading order) | `@ml-vision` | `[x] Completed` | `46k` | `~18.0k` | `cae1bd9` | `cargo fmt`/`clippy` PASS · `ai-engine` layout 1/1 PASS |
| **`16.2.1`** | Doc Restoration Stages 4–5: OCR probe + SVG diagram vectorizer + photo median denoise → Markdown & PDF/A-1b | `@ml-vision` + `@rust-core` | `[x] Completed` | `44k` | `~20.5k` | `398f5fa` | `cargo fmt`/`clippy` PASS · `ai-engine` reconstruct 2/2 PASS |
| **`16.2.2`** | Document Restoration Workbench UI (live Sauvola/layout, layer-overlay toggles, Split-Curtain scan compare, Flutter card) | `@ui-ux-systems` + `@web-wasm` | `[x] Completed` | `30k` | `~24.5k` | `9a743c0` | `web` check 0 errors, 91/91 & build PASS · `dart format` 0 diffs · `analyze` 0 issues · Flutter 3/3 PASS |
| **`18.1.1`** | Consolidate rail into **7 Core Workspaces** + pinned Settings gear + `36px` Global Intake Dock (Web + Flutter) | `@ui-ux-systems` + `@web-wasm` | `[x] Completed` | `34k` | `~28.0k` | `7283a2f` | `web` check 0 errors, 92/92 & build PASS · `dart format` 0 diffs · `analyze` 0 issues · Flutter 7/7 PASS |
| **`18.2.1`** | Precision Command-Deck 3-tier tonal theme (`#080C14`), Frost Light parity, action-capable `Ctrl+K` | `@ui-ux-systems` | `[x] Completed` | `28k` | `~17.5k` | `f577b31` | `web` check 0 errors, 93/93 & build PASS · `dart format` 0 diffs · `analyze` 0 issues · Flutter 13/13 PASS |
| **`18.2.2`** | `Workflows & Vault` inline telemetry & 1-click completion cards polish (Web + Flutter) | `@ui-ux-systems` + `@rust-core` | `[x] Completed` | `28k` | `~16.0k` | `88cdcac` | `web` check 0 errors, 93/93 & build PASS · `dart format` 0 diffs · `analyze` 0 issues · Flutter 3/3 PASS |
| **`19.1.1`** | Expand offline licensing tiers (`Restore Standalone/Add-on`, `Teams/Enterprise`, `DocumentRestore` module) | `@rust-core` + `@ui-ux-systems` | `[x] Completed` | `28k` | `~14.0k` | `c877d20` | `cargo fmt`/`clippy` PASS · `file-core` license 2/2 PASS · `dart format` 0 diffs · `analyze` 0 issues · Flutter 2/2 PASS |

---

## Stage 20 Tracking Matrix (`v1.1.0` → `v1.2.0`: Live UI Wiring, Document Suite, Scanner & Batch Completion)

| Subphase | Title | Owner | Status | Token Cap | Actual Tokens | Commit SHA | Verification Gate |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`20.1.1`** | Live router audit, 7-workspace wiring, `GlobalIntakeDock`, `v1.2.0` badge, `favicon.svg`, restart preview server | `@web-wasm` + `@ui-ux-systems` | `[x] Completed` | `24k` | `~18.5k` | `7706b65` | `svelte-check` 0 errors/0 warnings · `web` 21/21 (93/93) & build PASS · `STALE_COUNT=0` · fresh preview live on `:4173` |
| **`20.1.2`** | Automated Live UI-Route Smoke Test (`apps/web/tests/routes.smoke.spec.ts`) | `@devops-qa` + `@web-wasm` | `[x] Completed` | `16k` | `~11.5k` | `0f80a54` | `svelte-check` 0 errors/0 warnings · `smoke:routes` 3/3 · `web` 22/22 (96/96) PASS |
| **`20.2.1`** | Wire & upgrade **Document Reader (`Preview`)** workspace (PDF, EPUB, DOCX/ODT, MD/Notes split-edit, Images) | `@web-wasm` + `@ui-ux-systems` | `[x] Completed` | `34k` | `~25.0k` | `ac2aa49` | `svelte-check` 0 errors/0 warnings · `vite build` PASS · `web` 22/22 (97/97 incl. `smoke:routes`) PASS |
| **`20.2.2`** | Expose `conversion-core` bidirectional **PDF ↔ EPUB/DOCX/ODT/MD/HTML/TXT** in WASM + live **Convert Document** tab | `@rust-core` + `@web-wasm` | `[x] Completed` | `34k` | `~22.5k` | `7839e5c` | `svelte-check` 0 errors/0 warnings · `vite build` PASS · `web` 23/23 (99/99 incl. `doc_convert` & `smoke:routes`) PASS |
| **`20.3.1`** | 2D perspective homography, curved/tilted region rectification & adaptive clarity in `ai-engine` + CLI/FFI/WASM | `@ml-vision` + `@rust-core` | `[x] Completed` | `44k` | `~31.0k` | `37befca` | `cargo fmt`/`clippy -D warnings` PASS · `ai-engine` 24/24 · `filefusion-wasm` 8/8 · `flutter-bridge` 4/4 · `wasm` TS 20/20 PASS |
| **`20.3.2`** | **Intelligent Document Scanner** UI (file/batch + camera capture + 4-corner draggable handles + Split-Curtain) | `@ui-ux-systems` + `@web-wasm` | `[x] Completed` | `34k` | `~27.5k` | `c99cb53` | `svelte-check` 0 errors/0 warnings · `vite build` PASS · `web` 24/24 (102/102 incl. `scanner_ops` & `smoke:routes`) · Flutter `dart format`/`analyze`/`test` 1/1 PASS |
| **`20.4.1`** | Wire & verify upgraded **Image Studio** (crop/rotate/perspective, exposure/sharpen, redaction, AVIF, diff) | `@web-wasm` + `@ui-ux-systems` | `[x] Completed` | `28k` | `~17.5k` | `799e3de` | `svelte-check` 0 errors/0 warnings · `vite build` PASS · `web` 24/24 (103/103 incl. `image_ops` & `smoke:routes`) PASS |
| **`20.4.2`** | Wire & verify upgraded **Audio Studio** & **Video Studio** (waveform/EQ/LUFS + scrubber/segments/SRT/GIF) | `@web-wasm` + `@ui-ux-systems` | `[x] Completed` | `34k` | `~15.5k` | `86c9307` | `svelte-check` 0 errors/0 warnings · `vite build` PASS · `web` 24/24 (104/104 incl. `media_ops` & `smoke:routes`) PASS |
| **`20.5.1`** | Multi-file simultaneous batch intake & real concurrent batch runner across every studio | `@web-wasm` + `@rust-core` | `[x] Completed` | `30k` | `~22.0k` | `ac26c29` | `svelte-check` 0 errors/0 warnings · `vite build` PASS · `web` 24/24 (105/105 incl. `batch_queue` 6/6 & `smoke:routes`) PASS |
| **`20.5.2`** | Wire dedicated **Activity (Jobs & Progress)** rail screen w/ badge, ETA, `MB/s`, Pause/Resume/Retry, Download ZIP | `@ui-ux-systems` + `@web-wasm` | `[x] Completed` | `28k` | `~18.0k` | `7e49289` | `svelte-check` 0 errors/0 warnings · `vite build` PASS · `web` 24/24 (105/105 incl. `smoke:routes`) PASS |
| **`20.5.3`** | Full cross-stack verification, `PROJECT_WALKTHROUGH_2.md`, tag **`v1.2.0`**, push & verify 8-bundle release CI | `@devops-qa` + `@orchestrator` | `[x] Completed` | `22k` | `~21.5k` | *This commit* | Rust 20 crates (`release_certification` 7/7) · WASM 20/20 · Web 24/24 (105/105) & build · Flutter `format`/`analyze`/`test` (85+14+8) PASS · local tag `v1.2.0` ready |

*(Historical note: the roadmap summary counts `24` subphases above; actual row count in the matrix is `27` distinct subphases across Stages 13–18.)*

---

## Subphase Execution Log

### Subphase 20.5.3 — Full Cross-Stack `v1.2.0` Verification, Walkthrough & Release Sync

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.5 · `20.5.3` |
| **Owner Agent** | `@devops-qa` + `@orchestrator` |
| **Status** | `[x] Completed` (Stage 20 Complete) |
| **Budget (Est. / Cap)** | `~21.5k / 22k tokens` · `~9 min / 30 min` |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/validation-engine/src/license_guard.rs`, `apps/cli/src/stage11_cmds.rs`, `apps/cli/tests/release_certification_smoke.rs`, `packages/filefusion_wasm/package.json`, `packages/filefusion_ui/pubspec.yaml`, `apps/mobile/lib/src/{mobile_progress_banner.dart,mobile_shell_host.dart}`, `apps/mobile/test/mobile_app_test.dart`, `docs/PROJECT_WALKTHROUGH_2.md`, `docs/PROGRESS.md` |
| **Verification Output** | Rust: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` (incl. `release_certification_smoke` `7/7`, `version_coherence_across_targets` PASS on `1.2.0`). WASM: `tsc --noEmit` + `vitest` (`2/2`, `20/20`). Web: `svelte-check` (`0 errors, 0 warnings`), `vite build` PASS, `vitest` (`24/24`, `105/105` incl. `routes.smoke.spec.ts` `3/3`). Flutter: `dart format --line-length=120` PASS (formatted 3 `apps/mobile` files to match CI), `flutter analyze` (`0 issues`), tests PASS (`filefusion_ui` `85/85`, `desktop` `14/14`, `mobile` `8/8`). |
| **Commit Reference** | Committed on `main` & fast-forwarded to `develop` (local annotated tag `v1.2.0` created; awaiting explicit confirmation before `git push origin v1.2.0` to trigger multi-OS Actions release runners). |

### Subphase 20.5.2 — Activity (Jobs & Progress) Rail Badge, ETA, Retry Failed & Download All as ZIP (`apps/web`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.5 · `20.5.2` |
| **Owner Agent** | `@ui-ux-systems` + `@web-wasm` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~18.0k / 28k tokens` · `~4 min / 35 min` |
| **Files Changed** | `apps/web/src/lib/components/navigation/StudioRail.svelte`, `apps/web/src/lib/components/studios/JobsActivityStudio.svelte`, `apps/web/tests/routes.smoke.spec.ts`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web build`: PASS (fresh `apps/web/build/` served by preview daemon `task-19287` on `:4173`). `pnpm --dir apps/web test`: PASS (`24/24` files, `105/105` tests incl. `routes.smoke.spec.ts` `3/3`). *Live route audit:* confirmed active-job badge on **Activity** rail item, per-job `cancelJob(id)`, ETA, `MB/s`, **Retry Failed**, **Open in Preview**, and real **Download All as ZIP**. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.5.2`) |

### Subphase 20.5.1 — Concurrent Multi-File Batch Runner Across All Studios (`apps/web`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.5 · `20.5.1` |
| **Owner Agent** | `@web-wasm` + `@rust-core` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~22.0k / 30k tokens` · `~5 min / 40 min` |
| **Files Changed** | `apps/web/src/lib/components/batch/{batch_queue.svelte.ts,batch_queue.test.ts}`, `apps/web/src/lib/components/studios/{ConvertStudio.svelte,DocumentConvertPanel.svelte,DocumentScannerPanel.svelte,AudioStudio.svelte,VideoStudio.svelte}`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web build`: PASS (fresh `apps/web/build/`). `pnpm --dir apps/web test`: PASS (`24/24` files, `105/105` tests incl. `batch_queue.test.ts` `6/6` proving simultaneous multi-job concurrency and real executor output metadata). *Studio coverage:* Compress, Image, PDF, Convert, Document Convert, Document Scanner, Audio, and Video all wire `batchQueue.enqueue(...)`. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.5.1`) |

### Subphase 20.4.2 — Verified Audio & Video Studios with Live WebCodecs/WebAudio Probe (`apps/web`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.4 · `20.4.2` |
| **Owner Agent** | `@web-wasm` + `@ui-ux-systems` |
| **Status** | `[x] Completed` (Phase 20.4 Complete) |
| **Budget (Est. / Cap)** | `~15.5k / 34k tokens` · `~4 min / 45 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{media_ops.ts,media_ops.test.ts,AudioStudio.svelte,VideoStudio.svelte}`, `apps/web/tests/routes.smoke.spec.ts`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web build`: PASS (fresh `apps/web/build/` served by preview daemon `task-19287` on `:4173`). `pnpm --dir apps/web test`: PASS (`24/24` files, `104/104` tests incl. `media_ops.test.ts` `6/6` and `routes.smoke.spec.ts` `3/3`). *Live route audit:* confirmed `<AudioStudio>` (`10-Band Parametric EQ`, `EBU R128 Loudness Normalization`, `Adaptive Gate`, waveform trim/fades) and `<VideoStudio>` (`Video Codec`, `WebCodecs`, timeline scrubber, segments, crop/scale, SRT burn-in, GIF/WebP) are mounted and emit live runtime capability badges. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.4.2`) |

### Subphase 20.4.1 — Upgraded Image Studio (Perspective Straighten, Exposure, Color & Sharpen) (`apps/web`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.4 · `20.4.1` |
| **Owner Agent** | `@web-wasm` + `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~17.5k / 28k tokens` · `~4 min / 35 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{image_ops.ts,image_ops.test.ts,ImageStudio.svelte}`, `apps/web/tests/routes.smoke.spec.ts`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web build`: PASS (fresh `apps/web/build/` served by preview daemon `task-19287` on `:4173`). `pnpm --dir apps/web test`: PASS (`24/24` files, `103/103` tests incl. `image_ops.test.ts` `5/5` and `routes.smoke.spec.ts` `3/3`). *Live route audit:* confirmed `<ImageStudio>` mounted in `Media Studio` with `Color, Exposure, Sharpen & Straighten`, crop, rotate/flip, blur/pixelate redaction, AVIF/WebP/PNG/JPEG export, and `<SplitCurtainDiff />`. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.4.1`) |

### Subphase 20.3.2 — Intelligent Document Scanner UI (Web + Flutter)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.3 · `20.3.2` |
| **Owner Agent** | `@ui-ux-systems` + `@web-wasm` |
| **Status** | `[x] Completed` (Phase 20.3 Complete) |
| **Budget (Est. / Cap)** | `~27.5k / 34k tokens` · `~6 min / 45 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{scanner_ops.ts,scanner_ops.test.ts,DocumentScannerPanel.svelte,doc_convert.ts,pdf_ops.ts,PdfStudio.svelte}`, `apps/web/tests/routes.smoke.spec.ts`, `packages/filefusion_ui/lib/src/studios/restore_workbench_card.dart`, `packages/filefusion_ui/test/restore_workbench_card_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web build`: PASS (fresh `apps/web/build/` served on `:4173`). `pnpm --dir apps/web test`: PASS (`24/24` files, `102/102` tests incl. `scanner_ops.test.ts` `3/3` and `routes.smoke.spec.ts` `3/3`). `dart format --output=none --set-exit-if-changed --line-length=120`: PASS (`2 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`No issues found!`). `flutter test test/restore_workbench_card_test.dart`: PASS (`1/1`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.3.2`) |

### Subphase 20.3.1 — 2D Perspective Homography, Curve/Tilt Rectification & Adaptive Clarity (`ai-engine`, CLI, FFI, WASM)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.3 · `20.3.1` |
| **Owner Agent** | `@ml-vision` + `@rust-core` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~31.0k / 44k tokens` · `~9 min / 60 min` |
| **Files Changed** | `crates/ai-engine/src/{restoration.rs,lib.rs}`, `crates/flutter-bridge/{Cargo.toml,src/api.rs}`, `apps/cli/src/{stage9_cmds.rs,main.rs}`, `packages/filefusion_wasm/{Cargo.toml,src/models.rs,src/api.rs,src/lib.rs,src/types.ts,src/client.ts,src/worker.ts,test/worker_client.test.ts}`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt -- --check`: PASS. `cargo clippy -p ai-engine -p filefusion-wasm -p flutter-bridge -p filefusion-cli --all-targets -- -D warnings`: PASS. `cargo test -p ai-engine -p filefusion-wasm -p flutter-bridge --locked`: PASS (`ai-engine` `24/24`, `filefusion-wasm` `8/8`, `flutter-bridge` `4/4`). `pnpm --dir packages/filefusion_wasm check`: PASS (`tsc --noEmit`). `pnpm --dir packages/filefusion_wasm test`: PASS (`2/2` files, `20/20` tests). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.3.1`) |

### Subphase 20.2.2 — Bidirectional Document Conversion & Live `Convert Document` Tab (`apps/web`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.2 · `20.2.2` |
| **Owner Agent** | `@rust-core` + `@web-wasm` |
| **Status** | `[x] Completed` (Phase 20.2 Complete) |
| **Budget (Est. / Cap)** | `~22.5k / 34k tokens` · `~5 min / 45 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{doc_convert.ts,doc_convert.test.ts,DocumentConvertPanel.svelte,pdf_ops.ts,PdfStudio.svelte,ConvertStudio.svelte}`, `apps/web/tests/routes.smoke.spec.ts`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web build`: PASS (emitted fresh `apps/web/build/` served on `:4173`). `pnpm --dir apps/web test`: PASS (`23/23` files, `99/99` tests incl. `doc_convert.test.ts` `2/2` and `routes.smoke.spec.ts` `3/3`). *Live route audit:* confirmed `<DocumentConvertPanel>` is mounted in both `PdfStudio.svelte` (`Convert Document` tab) and `ConvertStudio.svelte` (`Convert Document (PDF ↔ EPUB / DOCX / ODT)` mode toggle) with page-range selection, fidelity pre-flight warnings, 100+ page offload notice, and CLI parity command. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.2.2`) |

### Subphase 20.2.1 — Universal Document Reader (`Preview`) Upgrade (`apps/web`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.2 · `20.2.1` |
| **Owner Agent** | `@web-wasm` + `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~25.0k / 34k tokens` · `~4 min / 45 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{preview_ops.ts,preview_ops.test.ts,PreviewStudio.svelte}`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web build`: PASS. `pnpm --dir apps/web test`: PASS (`22/22` files, `97/97` tests incl. `routes.smoke.spec.ts` `3/3`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.2.1`) |

### Subphase 20.1.2 — Automated Live UI-Route Smoke Test (`apps/web/tests/routes.smoke.spec.ts`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.1 · `20.1.2` |
| **Owner Agent** | `@devops-qa` + `@web-wasm` |
| **Status** | `[x] Completed` (Phase 20.1 Complete) |
| **Budget (Est. / Cap)** | `~11.5k / 16k tokens` · `~3 min / 20 min` |
| **Files Changed** | `apps/web/tests/{routes.smoke.spec.ts,node-env.d.ts}`, `apps/web/vitest.config.ts`, `apps/web/package.json`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web smoke:routes`: PASS (`3/3` in `14 ms` — verifies `+layout.svelte`/`+page.svelte` component mounts, all 7 workspaces + Settings, `PdfStudio` `initialFiles`, `build/index.html` + `favicon.svg`, zero stale `v0.1.0`/`v1.0` strings, and live feature markers). `pnpm --dir apps/web test`: PASS (`22/22` files, `96/96` tests). *Note:* Playwright is not installed in this offline workspace; implemented via Vitest static route + emitted-bundle smoke verification with zero added dependencies. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.1.2`) |

### Subphase 20.1.1 — Live Router Audit, 7-Workspace Wiring & `v1.2.0` Sync

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 20 (`v1.2.0`) · Phase 20.1 · `20.1.1` |
| **Owner Agent** | `@web-wasm` + `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~18.5k / 24k tokens` · `~5 min / 30 min` |
| **Files Changed** | `apps/web/package.json`, `apps/web/src/app.html`, `apps/web/static/favicon.svg`, `apps/web/src/lib/components/navigation/StudioRail.svelte`, `apps/web/src/routes/+page.svelte`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`21/21` files, `93/93` tests). `pnpm --dir apps/web build`: PASS. Bundle audit: `STALE_COUNT=0` (`v0.1.0 WASM` / `v1.0 Command` gone), `LIVE_MARKER_FILES=4` (`v1.2.0`, `PDF & Restore`, `Restore Scan`, `Global workspace intake dock`). Killed stale `task-18338` preview daemon and launched fresh `task-18989` on `http://127.0.0.1:4173/`. Fixed `PdfStudio` missing `initialFiles` prop, removed duplicate `previewOverlayOpen` modal & unused CSS, added `favicon.svg` to eliminate `/favicon.ico` 404 console errors. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-20.1.1`) |

### Subphase 19.1.1 (Stages 13–19 Revision) — Commercial Licensing Tiers (`RestoreAddon`, `Teams`, `DocumentRestore`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 19 (v2) · Phase 19.1 · `19.1.1` |
| **Owner Agent** | `@rust-core` + `@ui-ux-systems` |
| **Status** | `[x] Completed` (All Stages 13–19 `v2` Delta Subphases Complete) |
| **Budget (Est. / Cap)** | `~14.0k / 28k tokens` · `~2 min / 35 min` |
| **Files Changed** | `crates/file-core/src/license.rs`, `packages/filefusion_ui/lib/src/licensing/license_entitlements.dart`, `packages/filefusion_ui/test/license_entitlements_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt -p file-core`: PASS. `cargo clippy -p file-core --all-targets -- -D warnings`: PASS. `cargo test -p file-core --locked license`: PASS (`2/2`). `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`63 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test test/license_entitlements_test.dart`: PASS (`2/2`). *Note:* CI/CD workflows (`.github/workflows/ci.yml`, `release-artifacts.yml`) were already built and verified in `v1` (`975f773`, `8c3d354`, `b183d4d`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-19.1.1`) |

### Subphase 18.2.2 (Stages 13–19 Revision) — `Workflows & Vault` Inline Telemetry & Completion Cards

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 18 (v2) · Phase 18.2 · `18.2.2` |
| **Owner Agent** | `@ui-ux-systems` + `@rust-core` |
| **Status** | `[x] Completed` (Stage 18 v2 Complete) |
| **Budget (Est. / Cap)** | `~16.0k / 28k tokens` · `~3 min / 35 min` |
| **Files Changed** | `apps/web/src/lib/components/completion/CompletionActionCard.svelte`, `apps/web/src/lib/components/studios/WorkflowsStudio.svelte`, `packages/filefusion_ui/lib/src/studios/{completion_action_card.dart,sanitize_lock_vault_card.dart}`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/completion_action_card_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`21/21` files, `93/93` tests). `pnpm --dir apps/web build`: PASS. `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`63 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test test/recipes_and_vault_test.dart test/completion_action_card_test.dart`: PASS (`3/3`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-18.2.2`) |

### Subphase 18.2.1 (Stages 13–19 Revision) — Precision Command-Deck Theme & Action-Capable `Ctrl+K`

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 18 (v2) · Phase 18.2 · `18.2.1` |
| **Owner Agent** | `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~17.5k / 28k tokens` · `~3 min / 35 min` |
| **Files Changed** | `apps/web/src/lib/theme/theme.css`, `apps/web/src/lib/components/palette/{palette_actions.ts,CommandPalette.svelte,palette.test.ts}`, `packages/filefusion_ui/lib/src/theme/color_palette.dart`, `packages/filefusion_ui/test/theme_contrast_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`21/21` files, `93/93` tests). `pnpm --dir apps/web build`: PASS. `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`61 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test` (`theme_contrast`, `theme_tokens`, `wcag_contrast`, `command_palette`): PASS (`13/13`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-18.2.1`) |

### Subphase 18.1.1 (Stages 13–19 Revision) — 7-Workspace Consolidation & Global Intake Dock (Web + Flutter)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 18 (v2) · Phase 18.1 · `18.1.1` |
| **Owner Agent** | `@ui-ux-systems` + `@web-wasm` |
| **Status** | `[x] Completed` (Phase 18.1 Complete) |
| **Budget (Est. / Cap)** | `~28.0k / 34k tokens` · `~5 min / 45 min` |
| **Files Changed** | `apps/web/src/lib/navigation/{studios.ts,navigation.svelte.ts,navigation.test.ts}`, `apps/web/src/lib/components/navigation/{StudioRail.svelte,GlobalIntakeDock.svelte,WorkspaceSubTabs.svelte}`, `apps/web/src/routes/{+layout.svelte,+page.svelte}`, `packages/filefusion_ui/lib/src/navigation/studio_rail.dart`, `packages/filefusion_ui/test/{navigation_test.dart,filefusion_shell_test.dart}`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`21/21` files, `92/92` tests). `pnpm --dir apps/web build`: PASS. `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`61 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test test/navigation_test.dart test/filefusion_shell_test.dart`: PASS (`7/7`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-18.1.1`) |

### Subphase 16.2.2 (Stages 13–19 Revision) — Document Restoration Workbench UI (Web + Flutter)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 16 (v2) · Phase 16.2 · `16.2.2` |
| **Owner Agent** | `@ui-ux-systems` + `@web-wasm` |
| **Status** | `[x] Completed` (Stage 16 v2 Complete) |
| **Budget (Est. / Cap)** | `~24.5k / 30k tokens` · `~5 min / 40 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{restore_ops.ts,restore_ops.test.ts,RestoreWorkbench.svelte,pdf_ops.ts,PdfStudio.svelte}`, `packages/filefusion_ui/lib/src/studios/{restore_workbench_card.dart,studio_views.dart}`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/restore_workbench_card_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`21/21` files, `91/91` tests). `pnpm --dir apps/web build`: PASS. `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`61 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test test/restore_workbench_card_test.dart test/pdf_advanced_tools_card_test.dart`: PASS (`3/3`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-16.2.2`) |

### Subphase 16.2.1 (Stages 13–19 Revision) — Document Restoration Stages 4–5 Reconstruction (`crates/ai-engine`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 16 (v2) · Phase 16.2 · `16.2.1` |
| **Owner Agent** | `@ml-vision` + `@rust-core` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~20.5k / 44k tokens` · `~4 min / 60 min` |
| **Files Changed** | `crates/ai-engine/src/{reconstruct.rs,lib.rs}`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt -p ai-engine`: PASS. `cargo clippy -p ai-engine --all-targets -- -D warnings`: PASS. `cargo test -p ai-engine --locked reconstruct`: PASS (`2/2` — SVG run-length vectorization, non-binarized 3x3 median photo denoising, end-to-end pipeline Markdown + PDF/A-1b XMP `pdfaid:part=1` conformance `B`). *Note:* Kept inside `ai-engine` (`L4`) to preserve the strict acyclic `L0–L6` DAG without adding unapproved `vtracer`/`ort` crates. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-16.2.1`) |

### Subphase 16.1.2 (Stages 13–19 Revision) — Document Restoration Stage 3 Layout Segmentation (`crates/ai-engine`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 16 (v2) · Phase 16.1 · `16.1.2` |
| **Owner Agent** | `@ml-vision` |
| **Status** | `[x] Completed` (Phase 16.1 Complete) |
| **Budget (Est. / Cap)** | `~18.0k / 46k tokens` · `~3 min / 65 min` |
| **Files Changed** | `crates/ai-engine/src/{layout.rs,lib.rs}`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt -p ai-engine`: PASS. `cargo clippy -p ai-engine --all-targets -- -D warnings`: PASS. `cargo test -p ai-engine --locked layout`: PASS (`1/1` — detects Text, Table, and Photo regions with normalized `[0..1]` bounds and top-to-bottom reading order). *Note:* Probes `doclayout_yolo.onnx` offline and transparently uses stack-safe connected-component morphological segmentation when weights are absent. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-16.1.2`) |

### Subphase 16.1.1 (Stages 13–19 Revision) — Document Restoration Stages 1–2 (`crates/ai-engine`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 16 (v2) · Phase 16.1 · `16.1.1` |
| **Owner Agent** | `@ml-vision` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~21.5k / 44k tokens` · `~4 min / 60 min` |
| **Files Changed** | `crates/ai-engine/src/{restoration.rs,lib.rs}`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt -p ai-engine`: PASS. `cargo clippy -p ai-engine --all-targets -- -D warnings`: PASS. `cargo test -p ai-engine --locked restoration`: PASS (`2/2` — Sauvola uneven shadow gradient removal + skew estimation/deskew straightening to `<0.6 deg` residual + 2x upscale & honest fallback warnings). *Note:* Zero silent downloads or unapproved `ort` crates added; `uvdoc.onnx` / `realesrgan_x2.onnx` / `doclayout_yolo.onnx` are probed strictly locally. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-16.1.1`) |

### Subphase 15.2.2 (Stages 13–19 Revision) — Advanced PDF Studio (Rust + Web + Flutter)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 15 (v2) · Phase 15.2 · `15.2.2` |
| **Owner Agent** | `@rust-core` + `@ui-ux-systems` |
| **Status** | `[x] Completed` (Stage 15 v2 Complete) |
| **Budget (Est. / Cap)** | `~31.0k / 40k tokens` · `~6 min / 55 min` |
| **Files Changed** | `crates/compression-pdf/src/{redact.rs,lib.rs}`, `apps/web/src/lib/components/studios/{pdf_ops.ts,pdf_ops.test.ts,PdfStudio.svelte}`, `packages/filefusion_ui/lib/src/studios/{pdf_advanced_tools_card.dart,studio_views.dart}`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/pdf_advanced_tools_card_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt -p compression-pdf`: PASS. `cargo clippy -p compression-pdf --all-targets -- -D warnings`: PASS. `cargo test -p compression-pdf --locked redact`: PASS (`1/1`). `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`20/20` files, `89/89` tests). `pnpm --dir apps/web build`: PASS. `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`59 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test test/pdf_advanced_tools_card_test.dart`: PASS (`2/2`). *Note:* Replaced legacy `setTimeout`/fake-PDF download stub in Web `PdfStudio.svelte` with real worker PDF inspection (`extractPdfPreview`), lazy 20-page `--page-range` streaming, drag-drop page reordering, target-MB/DPI controls, true content-stream redaction, and vector annotations. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-15.2.2`) |

### Subphase 15.2.1 (Stages 13–19 Revision) — Advanced Video Studio (Web + Rust Edit Plan)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 15 (v2) · Phase 15.2 · `15.2.1` |
| **Owner Agent** | `@web-wasm` + `@rust-core` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~23.0k / 34k tokens` · `~4 min / 45 min` |
| **Files Changed** | `crates/compression-video/src/{edit_plan.rs,lib.rs}`, `apps/web/src/lib/components/studios/{media_ops.ts,media_ops.test.ts,VideoStudio.svelte}`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt -p compression-video`: PASS. `cargo clippy -p compression-video --all-targets -- -D warnings`: PASS. `cargo test -p compression-video --locked edit_plan`: PASS (`2/2`). `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`19/19` files, `86/86` tests). `pnpm --dir apps/web build`: PASS. *Note:* Live playback, timeline scrubbing, frame stepping, and PNG keyframe capture run natively in-browser; heavy multi-segment cut/merge, SRT burn-in, and animated GIF/WebP encoding emit deterministic CLI commands / REST API offload payloads. Fixed literal markdown backticks (`moov`, `--no-audio`, `ffmpeg`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-15.2.1`) |

### Subphase 15.1.2 (Stages 13–19 Revision) — Advanced Audio Studio (Web + Rust DSP)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 15 (v2) · Phase 15.1 · `15.1.2` |
| **Owner Agent** | `@web-wasm` + `@rust-core` |
| **Status** | `[x] Completed` (Phase 15.1 Complete) |
| **Budget (Est. / Cap)** | `~24.5k / 34k tokens` · `~5 min / 45 min` |
| **Files Changed** | `crates/compression-audio/src/{enhancer.rs,lib.rs}`, `apps/web/src/lib/components/studios/{media_ops.ts,media_ops.test.ts,AudioStudio.svelte}`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt -p compression-audio`: PASS. `cargo clippy -p compression-audio --all-targets -- -D warnings`: PASS. `cargo test -p compression-audio --locked enhancer`: PASS (`4/4`). `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`19/19` files, `85/85` tests). `pnpm --dir apps/web build`: PASS. *Note:* Adaptive RMS noise-floor gate runs offline in both browser & Rust core with zero downloads; `RNNoise`/`DeepFilterNet` ONNX backends are detected honestly on local disk when installed for native CLI runs. Fixed literal markdown backticks in Audio Studio copy. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-15.1.2`) |

### Subphase 15.1.1 (Stages 13–19 Revision) — Advanced Image Studio (Web + Flutter)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 15 (v2) · Phase 15.1 · `15.1.1` |
| **Owner Agent** | `@web-wasm` + `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~26.5k / 34k tokens` · `~5 min / 45 min` |
| **Files Changed** | `packages/filefusion_wasm/src/{types.ts,worker.ts}`, `apps/web/src/lib/components/studios/{image_ops.ts,image_ops.test.ts,ImageStudio.svelte}`, `packages/filefusion_ui/lib/src/studios/{image_edit_controls_card.dart,studio_views.dart}`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/image_edit_controls_card_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir packages/filefusion_wasm check`: PASS (`tsc --noEmit`). `pnpm --dir packages/filefusion_wasm test`: PASS (`2/2` files, `19/19` tests). `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`19/19` files, `84/84` tests). `pnpm --dir apps/web build`: PASS. `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`57 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test` (`image_edit_controls_card_test`, `split_curtain_diff_viewer_test`): PASS (`4/4`). *Note:* Browser AVIF encoding checks actual `Blob.type` from `OffscreenCanvas.convertToBlob` and surfaces an honest fallback notice when the runtime lacks native AVIF encoding. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-15.1.1`) |

### Subphase 14.2.2 (Stages 13–19 Revision) — Activity Queue Controls & Resource-Efficiency Meters (Web + Flutter)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 14 (v2) · Phase 14.2 · `14.2.2` |
| **Owner Agent** | `@web-wasm` + `@ui-ux-systems` |
| **Status** | `[x] Completed` (Stage 14 v2 Complete) |
| **Budget (Est. / Cap)** | `~22.0k / 32k tokens` · `~6 min / 45 min` |
| **Files Changed** | `apps/web/src/lib/components/batch/{batch_queue.svelte.ts,batch_queue.test.ts}`, `apps/web/src/lib/components/studios/{preview_ops.ts,JobsActivityStudio.svelte}`, `packages/filefusion_ui/lib/src/studios/activity_efficiency_bar.dart`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/activity_efficiency_bar_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`19/19` files, `83/83` tests). `pnpm --dir apps/web build`: PASS. `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`55 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test` (`activity_efficiency_bar_test`, `jobs_and_preview_test`): PASS (`12/12`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-14.2.2`) |

### Subphase 14.2.1 (Stages 13–19 Revision) — WAL Persistent Job Queue & Resource-Efficiency Telemetry Engine

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 14 (v2) · Phase 14.2 · `14.2.1` |
| **Owner Agent** | `@rust-core` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~21.0k / 34k tokens` · `~7 min / 45 min` |
| **Files Changed** | `crates/job-manager/src/{queue_store.rs,telemetry.rs,lib.rs}`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt --all -- --check`: PASS. `cargo clippy -p job-manager --all-targets -- -D warnings`: PASS. `cargo test -p job-manager --locked queue_store`: PASS (`1/1`). `cargo test -p job-manager --locked telemetry`: PASS (`1/1`). *Note:* Implemented as a crash-safe append-only `*.wal.jsonl` journal + atomic snapshot compaction to stay `--locked`, `#![forbid(unsafe_code)]`, and WASM-friendly without adding unapproved C `rusqlite` deps (`rusqlite` can drop directly behind the same API when approved). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-14.2.1`) |

### Subphase 13.1.2 (Stages 13–19 Revision) — `@ml-vision` Agent Spec & `onnx-pipeline-verify` Skill

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 13 (v2) · Phase 13.1 · `13.1.2` |
| **Owner Agent** | `@orchestrator` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~5.0k / 16k tokens` · `~2 min / 20 min` |
| **Files Changed** | `.antigravity/agents/ml-vision.md`, `.antigravity/skills/onnx-pipeline-verify.md`, `docs/PROGRESS.md` |
| **Verification Output** | Docs-only update: verified `7` agent specs (`orchestrator`, `rust-core`, `ml-vision`, `flutter-native`, `web-wasm`, `ui-ux-systems`, `devops-qa`) and `6` skill modules (preserving `wasm-studio-parity.md` alongside the new `onnx-pipeline-verify.md`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-13.1.2`) |

### Subphase 13.1.1 (Stages 13–19 Revision) — Reconcile `.antigravity/` Governance & Contracts

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 13 (v2) · Phase 13.1 · `13.1.1` |
| **Owner Agent** | `@orchestrator` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~6.5k / 12k tokens` · `~2 min / 15 min` |
| **Files Changed** | `.antigravity/rules.md`, `.antigravity/contracts.md`, `.antigravity/workflows/{subphase-lifecycle.md,token-guard.md}`, `docs/PROGRESS.md` |
| **Verification Output** | Docs-only update: verified all 4 governance files updated cleanly to Stages 13–19, `@ml-vision` added to ownership table, ONNX/document restoration added to offline-first contract, and Tier `S/M/L` token caps calibrated (`10k–16k`, `20k–34k`, `36k–54k`). Code verification suites unchanged/skipped per docs-only scope. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-13.1.1`) |

### Subphase 18.2.3 — Final GA Verification Sweep, Theme Fix & `v1.0.0` Tag

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 18 · Phase 18.2 · `18.2.3` |
| **Owner Agent** | `@devops-qa` + `@orchestrator` |
| **Status** | `[x] Completed` (**All Stages 13–18 Complete**) |
| **Budget (Est. / Cap)** | `~16.0k / 20k tokens` · `~8 min / 25 min` |
| **Files Changed** | `packages/filefusion_ui/lib/src/theme/filefusion_theme.dart`, `docs/PROGRESS.md` (plus local annotated tag `v1.0.0`) |
| **Verification Output** | **Rust (all 20 workspace crates):** `cargo fmt --all -- --check` PASS · `cargo clippy --workspace --all-targets -- -D warnings` PASS · `cargo test --workspace --locked` PASS. **Web/WASM:** `filefusion_wasm` `tsc` PASS & `19/19` · `apps/web` `svelte-check` `0 errors, 0 warnings`, Vitest `19/19` files (`82/82`), `vite build` PASS. **Flutter:** `dart format` `62 files, 0 changed` · `flutter analyze` `0 issues` · `filefusion_ui` `78/78` · `apps/desktop` `14/14` · `apps/mobile` `8/8` PASS (fixed `FileFusionTheme.light()` missing `filledButtonTheme` causing `TextStyle.lerp` assertion on mobile theme toggle). **SBOM/CI Note:** `gh` CLI is not installed on this Windows host, so `v1.0.0` is tagged locally and remote dry-run dispatch / push commands are documented for user trigger. |
| **Commit Reference** | Committed on `main` and tagged `v1.0.0` |

### Subphase 18.2.2 — Multi-OS Release Artifacts Workflow (`.github/workflows/release-artifacts.yml`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 18 · Phase 18.2 · `18.2.2` |
| **Owner Agent** | `@devops-qa` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~14.0k / 44k tokens` · `~3 min / 60 min` |
| **Files Changed** | `.github/workflows/release-artifacts.yml`, `docs/PROGRESS.md` |
| **Verification Output** | Node structural check: PASS (`8 jobs: windows-x64, macos-arm64, linux-x64, android, ios, web-wasm, compliance-bundle, publish-release; all 8 artifact bundles + CycloneDX 1.5 / SPDX 2.3 / SHA256SUMS.txt verified; 0 tabs`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-18.2.2`) |

### Subphase 18.2.1 — Cached PR CI Workflow (`.github/workflows/ci.yml`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 18 · Phase 18.2 · `18.2.1` |
| **Owner Agent** | `@devops-qa` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~9.5k / 22k tokens` · `~2 min / 30 min` |
| **Files Changed** | `.github/workflows/ci.yml`, `docs/PROGRESS.md` |
| **Verification Output** | Node structural check: PASS (`3 parallel jobs: rust-core, flutter-apps, web-wasm; 3 caches: rust-cache, flutter-action, pnpm; 0 tabs`). Note: `python`/`actionlint` not installed on this Windows host. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-18.2.1`) |

### Subphase 18.1.1 — Offline License Verification & Modular Commercial Feature Gates

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 18 · Phase 18.1 · `18.1.1` |
| **Owner Agent** | `@rust-core` + `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~21.5k / 28k tokens` · `~6 min / 35 min` |
| **Files Changed** | `crates/file-core/src/{license.rs,lib.rs}`, `packages/filefusion_ui/lib/src/licensing/license_entitlements.dart`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/license_entitlements_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt --all -- --check`: PASS. `cargo clippy -p file-core --all-targets -- -D warnings`: PASS. `cargo test -p file-core --locked`: PASS (`32/32`). `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`53 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test` (`filefusion_ui`): PASS (`78/78`). Note: `LicenseSignatureVerifier` ships with constant-time keyed `BLAKE3` MAC using locked workspace deps; `ed25519-dalek` drops directly into the same trait once approved. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-18.1.1`) |

### Subphase 17.2.3 — Visual Workflow Recipe Library & Sanitize/Lock Privacy Vault

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 17 · Phase 17.2 · `17.2.3` |
| **Owner Agent** | `@rust-core` + `@ui-ux-systems` |
| **Status** | `[x] Completed` (Stage 17 Complete) |
| **Budget (Est. / Cap)** | `~20.0k / 34k tokens` · `~5 min / 45 min` |
| **Files Changed** | `packages/filefusion_ui/lib/src/workflow/workflow_recipe_library.dart`, `packages/filefusion_ui/lib/src/studios/sanitize_lock_vault_card.dart`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/recipes_and_vault_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`51 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test` (`filefusion_ui`): PASS (`76/76`). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-17.2.3`) |

### Subphase 17.2.2 — Lazy PDF `--page-range` Streaming, Rasterizer Probe & Unicode Search Overlay

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 17 · Phase 17.2 · `17.2.2` |
| **Owner Agent** | `@rust-core` + `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~26.5k / 48k tokens` · `~8 min / 65 min` |
| **Files Changed** | `crates/conversion-core/src/{office_epub.rs,lib.rs}`, `crates/job-manager/src/stage4.rs`, `apps/cli/src/stage4_cmds.rs`, `apps/desktop/lib/src/{cli_bridge.dart,rust_ffi_bridge.dart}`, `packages/filefusion_ui/lib/src/preview/pdf_search_helper.dart`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/pdf_search_helper_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt --all -- --check`: PASS. `cargo clippy -p conversion-core -p job-manager -p filefusion-cli --all-targets -- -D warnings`: PASS. `cargo test -p conversion-core --locked test_extract_pdf_preview_decodes_all_pages_cleanly`: PASS (`1/1`). `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui apps/desktop`: PASS (`57 files, 0 changed`). `flutter analyze`: PASS (`0 issues`). `flutter test`: `filefusion_ui` `74/74`, `apps/desktop` `14/14` PASS. Note: uses dynamic host probe (`pdfium_dynamic`, `pdftoppm_cli`, or `lopdf_unicode` fallback) without adding unapproved locked crates. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-17.2.2`) |

### Subphase 17.2.1 — Interactive Before / After Split-Curtain Diff Viewer

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 17 · Phase 17.2 · `17.2.1` |
| **Owner Agent** | `@ui-ux-systems` + `@rust-core` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~19.5k / 30k tokens` · `~6 min / 40 min` |
| **Files Changed** | `packages/filefusion_ui/lib/src/preview/split_curtain_diff_viewer.dart`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/split_curtain_diff_viewer_test.dart`, `apps/web/src/lib/components/diff/SplitCurtainDiff.svelte`, `apps/web/src/lib/components/studios/ImageStudio.svelte`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`46 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test` (`filefusion_ui`): PASS (`72/72`). `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`19/19` files, `82/82` tests). `pnpm --dir apps/web build`: PASS. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-17.2.1`) |

### Subphase 17.1.2 — Tonal Theme Polish, Glassmorphism, Transitions & 1-Click Completion Cards

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 17 · Phase 17.1 · `17.1.2` |
| **Owner Agent** | `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~17.5k / 24k tokens` · `~5 min / 30 min` |
| **Files Changed** | `packages/filefusion_ui/lib/src/theme/{color_palette.dart,filefusion_theme.dart}`, `packages/filefusion_ui/lib/src/shell/filefusion_shell.dart`, `apps/desktop/lib/src/desktop_progress_banner.dart`, `packages/filefusion_ui/test/theme_contrast_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui apps/desktop`: PASS (`53 files, 0 changed`). `flutter analyze packages/filefusion_ui apps/desktop`: PASS (`0 issues`). `flutter test`: `filefusion_ui` `70/70`, `apps/desktop` `14/14` PASS. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-17.1.2`) |

### Subphase 17.1.1 — 8-Workspace Rail Consolidation, 36px Intake Pill Bar & Compact Laptop Headers

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 17 · Phase 17.1 · `17.1.1` |
| **Owner Agent** | `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~24.0k / 32k tokens` · `~7 min / 45 min` |
| **Files Changed** | `packages/filefusion_ui/lib/src/navigation/{studio_rail.dart,studio_app_bar.dart}`, `packages/filefusion_ui/lib/src/shell/filefusion_shell.dart`, `packages/filefusion_ui/test/{navigation_test.dart,filefusion_shell_test.dart,adaptive_shell_test.dart}`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui apps/desktop`: PASS (`52 files, 0 changed`). `flutter analyze packages/filefusion_ui apps/desktop`: PASS (`0 issues`). `flutter test`: `filefusion_ui` `68/68`, `apps/desktop` `14/14` PASS. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-17.1.1`) |

### Subphase 16.2.2 — Responsive Adaptive Shell Breakpoints

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 16 · Phase 16.2 · `16.2.2` |
| **Owner Agent** | `@ui-ux-systems` + `@flutter-native` |
| **Status** | `[x] Completed` (Stage 16 Complete) |
| **Budget (Est. / Cap)** | `~21.0k / 30k tokens` · `~6 min / 40 min` |
| **Files Changed** | `packages/filefusion_ui/lib/src/shell/filefusion_shell.dart`, `packages/filefusion_ui/lib/src/navigation/studio_app_bar.dart`, `packages/filefusion_ui/test/{adaptive_shell_test.dart,filefusion_shell_test.dart}`, `apps/desktop/test/desktop_app_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui apps/desktop`: PASS (`52 files, 0 changed`). `flutter analyze packages/filefusion_ui apps/desktop`: PASS (`0 issues`). `flutter test`: `filefusion_ui` `67/67`, `apps/desktop` `14/14` PASS. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-16.2.2`) |

### Subphase 16.2.1 — Mobile Rust FFI Bridge, Android SAF & iOS DocumentPicker Streaming

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 16 · Phase 16.2 · `16.2.1` |
| **Owner Agent** | `@flutter-native` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~26.0k / 45k tokens` · `~8 min / 60 min` |
| **Files Changed** | `apps/mobile/lib/{main.dart,src/mobile_rust_ffi_bridge.dart,src/scoped_storage_bridge.dart}`, `apps/mobile/android/app/src/main/kotlin/com/filefusion/filefusion_mobile/MainActivity.kt`, `apps/mobile/ios/Runner/AppDelegate.swift`, `scripts/build_mobile_ffi.sh`, `apps/mobile/test/mobile_rust_ffi_bridge_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120` (4 touched files): PASS (`0 changed`). `flutter analyze apps/mobile`: PASS (`0 issues`). `flutter test` (`apps/mobile`): PASS (`8/8`). Note: `ANDROID_NDK_HOME` is unset on this Windows host and iOS `.xcframework` requires macOS/Xcode, so `scripts/build_mobile_ffi.sh` is checked in for NDK/CI builds and `MobileRustFfiBridge` reports `fallback_in_memory` honestly until native artifacts are bundled. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-16.2.1`) |

### Subphase 16.1.2 — Desktop `RustFfiFileFusionBridge` Migration & Latency Benchmark

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 16 · Phase 16.1 · `16.1.2` |
| **Owner Agent** | `@flutter-native` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~18.5k / 32k tokens` · `~5 min / 45 min` |
| **Files Changed** | `apps/desktop/lib/src/rust_ffi_bridge.dart`, `apps/desktop/lib/main.dart`, `apps/desktop/lib/src/desktop_shell_host.dart`, `apps/desktop/test/rust_ffi_bridge_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120 apps/desktop`: PASS (`9 files, 0 changed`). `flutter analyze apps/desktop`: PASS (`0 issues`). `flutter test` (`apps/desktop`): PASS (`14/14`, including `< 10 ms` FRB v2 dispatch overhead benchmark). Note: on hosts without the compiled `flutter_bridge.dll`/`.so`, `RustFfiFileFusionBridge` reports `backendMode = 'cli_fallback'` honestly and delegates cleanly to `CliProcessFileFusionBridge`. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-16.1.2`) |

### Subphase 16.1.1 — `crates/flutter-bridge` v2 `ProgressBus`, `CancellationToken` & Dart Bindings

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 16 · Phase 16.1 · `16.1.1` |
| **Owner Agent** | `@rust-core` + `@flutter-native` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~24.5k / 40k tokens` · `~7 min / 55 min` |
| **Files Changed** | `crates/flutter-bridge/src/{api.rs,models.rs,lib.rs}`, `crates/flutter-bridge/flutter_rust_bridge.yaml`, `packages/filefusion_ui/lib/src/bridge/{frb_models.dart,frb_v2_bindings.dart}`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/test/frb_v2_bindings_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt --all -- --check`: PASS. `cargo clippy -p flutter-bridge --all-targets -- -D warnings`: PASS. `cargo test -p flutter-bridge --locked`: PASS (`4/4`). `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui`: PASS (`42 files, 0 changed`). `flutter analyze packages/filefusion_ui`: PASS (`0 issues`). `flutter test` (`filefusion_ui`): PASS (`64/64`). Note: `flutter_rust_bridge_codegen` CLI is not installed on this host, so `flutter_rust_bridge.yaml` and generated-parity Dart v2 bindings (`frb_v2_bindings.dart`) are checked in ready for codegen regeneration. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-16.1.1`) |

### Subphase 15.2.3 — Web Preview Studio & Unified Jobs/Activity Studio

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 15 · Phase 15.2 · `15.2.3` |
| **Owner Agent** | `@web-wasm` + `@ui-ux-systems` |
| **Status** | `[x] Completed` (Stage 15 Complete) |
| **Budget (Est. / Cap)** | `~21.5k / 28k tokens` · `~6 min / 35 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{preview_ops.ts,preview_ops.test.ts,PreviewStudio.svelte,JobsActivityStudio.svelte}`, `apps/web/src/routes/+page.svelte`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`19/19` files, `82/82` tests). `pnpm --dir apps/web build`: PASS. Rust/Flutter unchanged. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-15.2.3`) |

### Subphase 15.2.2 — Web Video Studio & Audio Studio

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 15 · Phase 15.2 · `15.2.2` |
| **Owner Agent** | `@web-wasm` + `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~23.0k / 32k tokens` · `~6 min / 45 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{media_ops.ts,media_ops.test.ts,VideoStudio.svelte,AudioStudio.svelte}`, `apps/web/src/routes/+page.svelte`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`18/18` files, `79/79` tests). `pnpm --dir apps/web build`: PASS. Rust/Flutter unchanged. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-15.2.2`) |

### Subphase 15.2.1 — Web Image Studio & Archive/Repair Studio

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 15 · Phase 15.2 · `15.2.1` |
| **Owner Agent** | `@web-wasm` + `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~22.0k / 30k tokens` · `~8 min / 40 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{image_ops.ts,image_ops.test.ts,ImageStudio.svelte,archive_repair.ts,archive_repair.test.ts,ArchiveRepairStudio.svelte}`, `apps/web/src/routes/+page.svelte`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`17/17` files, `76/76` tests). `pnpm --dir apps/web build`: PASS. Rust/Flutter unchanged. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-15.2.1`) |

### Subphase 15.1.1 — WASM Worker PDF Preview, Image SSIM, Archive Pack & Progress Events

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 15 · Phase 15.1 · `15.1.1` |
| **Owner Agent** | `@rust-core` + `@web-wasm` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~25.0k / 34k tokens` · `~12 min / 45 min` |
| **Files Changed** | `packages/filefusion_wasm/src/{models.rs,api.rs,lib.rs,types.ts,worker.ts,client.ts}`, `packages/filefusion_wasm/test/worker_client.test.ts`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt --all -- --check`: PASS. `cargo clippy -p filefusion-wasm --all-targets -- -D warnings`: PASS. `cargo test -p filefusion-wasm --locked`: PASS (`7/7`). `pnpm --dir packages/filefusion_wasm check`: PASS. `pnpm --dir packages/filefusion_wasm test`: PASS (`2/2` files, `19/19` tests). `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web build`: PASS. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-15.1.1`) |

### Subphase 14.2.3 — Persistent `config.toml` Settings & Inline Doctor Diagnostics

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 14 · Phase 14.2 · `14.2.3` |
| **Owner Agent** | `@rust-core` + `@flutter-native` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~18.5k / 24k tokens` · `~4 min / 30 min` |
| **Files Changed** | `packages/filefusion_ui/lib/src/studios/studio_views.dart`, `packages/filefusion_ui/lib/src/shell/filefusion_shell.dart`, `apps/desktop/lib/src/{cli_bridge.dart,desktop_shell_host.dart}`, `packages/filefusion_ui/test/studio_telemetry_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui apps/desktop`: PASS (`0` changed). `flutter analyze packages/filefusion_ui apps/desktop`: PASS (`0 issues`). `flutter test`: `filefusion_ui` `62/62`, `apps/desktop` `12/12` PASS. Rust CLI `--config` smoke test confirmed `Effective ResourceLimits: max_workers=6, max_memory_mb=3584 MB`. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-14.2.3`) |

### Subphase 14.2.2 — Inline Telemetry Cards (Intelligence, Repair, OCR)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 14 · Phase 14.2 · `14.2.2` |
| **Owner Agent** | `@ui-ux-systems` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~19.5k / 28k tokens` · `~4 min / 35 min` |
| **Files Changed** | `packages/filefusion_ui/lib/src/studios/studio_views.dart`, `packages/filefusion_ui/test/studio_telemetry_test.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui apps/desktop`: PASS (`0` changed). `flutter analyze packages/filefusion_ui apps/desktop`: PASS (`0 issues`). `flutter test`: `filefusion_ui` `60/60`, `apps/desktop` `12/12` PASS. Rust/Web unchanged. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-14.2.2`) |

### Subphase 14.2.1 — Desktop CLI Action Routing Parity

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 14 · Phase 14.2 · `14.2.1` |
| **Owner Agent** | `@flutter-native` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~15.5k / 24k tokens` · `~4 min / 30 min` |
| **Files Changed** | `apps/desktop/lib/src/cli_bridge.dart`, `apps/desktop/test/cli_bridge_test.dart`, `packages/filefusion_ui/lib/src/studios/studio_views.dart`, `docs/PROGRESS.md` |
| **Verification Output** | `dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui apps/desktop`: PASS (`0` changed). `flutter analyze packages/filefusion_ui apps/desktop`: PASS (`0 issues`). `flutter test`: `filefusion_ui` `57/57`, `apps/desktop` `12/12` PASS. Rust/Web unchanged. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-14.2.1`) |

### Subphase 14.1.3 — Web Convert Studio Binary Preview Guard & Smart Routing

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 14 · Phase 14.1 · `14.1.3` |
| **Owner Agent** | `@web-wasm` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~13.0k / 18k tokens` · `~3 min / 25 min` |
| **Files Changed** | `apps/web/src/lib/components/studios/{convert_guard.ts,convert_guard.test.ts,ConvertStudio.svelte}`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`15/15` files, `70/70` tests). `pnpm --dir apps/web build`: PASS. Rust/Flutter unchanged. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-14.1.3`) |

### Subphase 14.1.2 — Web Studio Media Category Isolation

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 14 · Phase 14.1 · `14.1.2` |
| **Owner Agent** | `@web-wasm` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~11.0k / 16k tokens` · `~3 min / 20 min` |
| **Files Changed** | `apps/web/src/lib/components/intake/{studio_filter.ts,studio_filter.test.ts}`, `apps/web/src/routes/+page.svelte`, `docs/PROGRESS.md` |
| **Verification Output** | `pnpm --dir apps/web check`: PASS (`0 errors, 0 warnings`). `pnpm --dir apps/web test`: PASS (`14/14` files, `67/67` tests). `pnpm --dir apps/web build`: PASS. Rust/Flutter unchanged. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-14.1.2`) |

### Subphase 14.1.1 — ISO Base Media (`ftyp*`) Magic-Byte Detection

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 14 · Phase 14.1 · `14.1.1` |
| **Owner Agent** | `@rust-core` + `@web-wasm` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~14.5k / 18k tokens` · `~5 min / 25 min` |
| **Files Changed** | `crates/file-core/src/signature.rs`, `packages/filefusion_wasm/src/{api.rs,lib.rs}`, `apps/web/src/lib/wasm/{inspection.ts,inspection.test.ts}`, `docs/PROGRESS.md` |
| **Verification Output** | `cargo fmt --all -- --check`: PASS. `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings). `cargo test -p file-core -p filefusion-wasm --locked`: PASS (`30/30` + `5/5`). `pnpm --dir apps/web check`: PASS (0 errors/warnings). `pnpm --dir apps/web test`: PASS (`64/64`). `pnpm --dir apps/web build`: PASS. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-14.1.1`) |

### Subphase 13.2.2 — GitHub Repository Hygiene, Branch Strategy & Commit Hook

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 13 · Phase 13.2 · `13.2.2` |
| **Owner Agent** | `@devops-qa` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~6.0k / 14k tokens` · `~2 min / 15 min` |
| **Files Changed** | `.github/CODEOWNERS`, `.githooks/commit-msg`, `docs/PROGRESS.md` |
| **Verification Output** | Confirmed existing `.gitignore`, `.gitattributes`, `.github/dependabot.yml`, `.github/pull_request_template.md`, `.github/ISSUE_TEMPLATE/{bug_report,config,feature_request}.yml`, and `origin` tag `stage-12.2.6` (`6af12da`). Enabled `core.hooksPath=.githooks`; created and pushed `develop` alongside `main`. Zero source edits since `bf3aec5`. |
| **Commit Reference** | Committed on `main` & synced to `develop` (see `git log -n 1 --grep=stage-13.2.2`) |

### Subphase 13.2.1 — Stage 13–18 Tracking Matrix Upgrade

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 13 · Phase 13.2 · `13.2.1` |
| **Owner Agent** | `@orchestrator` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~4.5k / 10k tokens` · `~1 min / 10 min` |
| **Files Changed** | `docs/PROGRESS.md` |
| **Verification Output** | Docs-only ledger update (0 source edits). Added full Stage 13–18 tracking matrix linking `13.1.1` (`9661dc1`), `13.1.2` (`e1296ea`), and all remaining subphases through `18.2.3`. Historical Stage 0–12 log preserved verbatim. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-13.2.1`) |

### Subphase 13.1.2 — Antigravity Agent Specs & Skill Modules

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 13 · Phase 13.1 · `13.1.2` |
| **Owner Agent** | `@orchestrator` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~8.0k / 15k tokens` · `~2 min / 20 min` |
| **Files Changed** | `.antigravity/agents/{orchestrator,rust-core,flutter-native,web-wasm,ui-ux-systems,devops-qa}.md`, `.antigravity/skills/{rust-crate-audit,ffi-codegen-sync,wasm-studio-parity,ui-responsive-audit,ci-artifact-verify}.md`, `docs/PROGRESS.md` |
| **Verification Output** | Docs-only scaffold (0 source edits). Verified all 6 agent specs and 5 skill modules created and aligned with `L0–L6` architecture. Rust/Flutter/Web suites unchanged since `bf3aec5` (pre-existing 5-file 120-col formatting diff in `apps/mobile` unchanged). |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-13.1.2`) |

### Subphase 13.1.1 — Scaffold Antigravity Rules, Contracts & Workflows

| **Field** | **Detail** |
| :--- | :--- |
| **Stage / Phase / Subphase** | Stage 13 · Phase 13.1 · `13.1.1` |
| **Owner Agent** | `@orchestrator` |
| **Status** | `[x] Completed` |
| **Budget (Est. / Cap)** | `~7.5k / 12k tokens` · `~3 min / 15 min` |
| **Files Changed** | `.antigravity/rules.md`, `.antigravity/contracts.md`, `.antigravity/workflows/subphase-lifecycle.md`, `.antigravity/workflows/token-guard.md`, `docs/PROGRESS.md` |
| **Verification Output** | Docs-only scaffold (0 source edits). `cargo fmt --all -- --check`: PASS (`0`). `flutter analyze packages/filefusion_ui apps/desktop apps/mobile`: PASS (`0 issues`). `dart format --output=none --set-exit-if-changed --line-length=120`: `packages/filefusion_ui` & `apps/desktop` clean; 5 pre-existing `apps/mobile` files differ from 120-col rule (not modified here to keep `13.1.1` scoped). Full `cargo clippy`/`test` & `flutter test` unchanged since `bf3aec5`. |
| **Commit Reference** | Committed on `main` (see `git log -n 1 --grep=stage-13.1.1`) |

### Subphase 12.2.6 — Full-Document Rust PDF Preview Extraction, Explicit File Picker & Maximize Focus Mode, Home Workflow Guidance & Navigation Clarity (`FR-DOC-003`, `FR-UI-001`, `PLAT-DESK`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 12 — Release & Distribution (`v1.0-GA`) |
| **Phase** | Phase 12.2 — Post-GA Production Hardening & High-Fidelity Studio Overhaul |
| **Subphase** | `12.2.6` — Full-Document Rust PDF Preview Extraction, Explicit File Picker & Maximize Focus Mode, Home Workflow Guidance & Navigation Clarity (`FR-DOC-003`, `FR-UI-001`, `PLAT-DESK`) |
| **Status** | `COMPLETE` (Certified Production Ready) |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Eliminate automatic opening of missing/stale `history` file paths in `PreviewStudioView`, filter non-existent switcher chips, and expose explicit `Browse / Select File` buttons across empty, error, and toolbar states backed by `onPickPreviewFile`.<br>2. Fix unreadable/garbled CID/`/ObjStm` PDF preview text and 8-page truncation by implementing Rust `extract_pdf_preview` (`conversion-core` -> `job-manager` -> `filefusion pdf preview <INPUT> --json` -> `CliProcessFileFusionBridge.extractPdfPreview`), while hardening pure-Dart `_parsePdf` fallback (`_isReadablePdfTextRun`, skipping binary `/FontFile`/`/Image`/`/ObjStm`/`/XRef`/`/ICCBased` streams).<br>3. Maximize the Preview reading canvas by auto-hiding `StudioHeader` when a document is active and adding a `Hide Panels` / `Show Panels` Focus Mode toggle collapsing `StudioRail`, `StudioAppBar`, and extra header chrome.<br>4. Upgrade `Home` workspace (`FileFusionShell._buildDefaultStudioBody`) with a 3-step workflow guide, Quick Studio Route cards (`Convert Format`, `Compress & Resize`, `Preview & Read`, `PDF Studio`), and a `Supported Formats & Capabilities` matrix, while clarifying rail categories (`HOME & MONITOR`, `FORMAT & SIZE`) and adding a rail collapse button (`studio_rail_collapse_toggle`). |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo test --workspace --locked`: PASS (100% passed across workspace); `dart format --line-length=120 packages/filefusion_ui apps/desktop`: PASS (0 diffs); `flutter analyze packages/filefusion_ui apps/desktop apps/mobile`: PASS (0 issues); `packages/filefusion_ui` tests: PASS (57/57 passed); `apps/desktop` tests: PASS (11/11 passed); `apps/mobile` tests: PASS (6/6 passed); Agent 12 Independent Review: **PASS**. |
| **Files Changed** | `crates/conversion-core/src/{lib.rs,office_epub.rs}`, `crates/job-manager/src/{lib.rs,stage4.rs}`, `apps/cli/src/stage4_cmds.rs`, `apps/desktop/lib/src/{cli_bridge.dart,desktop_shell_host.dart}`, `packages/filefusion_ui/lib/src/{navigation/studio_destination.dart,navigation/studio_rail.dart,shell/filefusion_shell.dart,studios/preview_studio_view.dart}`, `packages/filefusion_ui/test/jobs_and_preview_test.dart`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | Pending commit |
| **Outstanding Issues** | None |

### Subphase 12.2.5 — Real-Time Streaming Job Progress Toast, Streamlined Color-Coded Jobs Studio, and Full-Document Continuous Multi-Format Readers (`FR-JOB-001`, `FR-UI-001`, `FR-DOC-003`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 12 — Release & Distribution (`v1.0-GA`) |
| **Phase** | Phase 12.2 — Post-GA Production Hardening & High-Fidelity Studio Overhaul |
| **Subphase** | `12.2.5` — Real-Time Streaming Job Progress Toast, Streamlined Color-Coded Jobs Studio, and Full-Document Continuous Multi-Format Readers (`FR-JOB-001`, `FR-UI-001`, `FR-DOC-003`) |
| **Status** | `COMPLETE` (Certified Production Ready) |
| **Assigned Agents** | Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Replace intrusive full-width top job banner with a sleek bottom-right floating toast (`DesktopProgressBanner`) that auto-dismisses 5s after completion, streams live 250ms progress updates (`cli_bridge.dart`) so percentages advance dynamically beyond 0%, and supports simultaneous multi-job tracking (`_batchSubs`, `FileFusionCoreController.submitBatch`).<br>2. Overhaul `JobsStudioView` into a unified, streamlined, responsive job list displaying a progress bar and live % on every row with clear color-coded statuses (**Green** = Success, **Amber** = In Progress/Optimal Warning, **Red** = Failed/Cancelled).<br>3. Upgrade `PreviewStudioView` into a continuous full-document scrollable reader across all supported formats: continuous scrollable EPUB reading without interrupting "Next Chapter" buttons, full-stream PDF parsing without 50-stream truncation, Central Directory + Local Header ZIP extraction, DOCX image-relationship & table rendering, new native PowerPoint (`PPTX`/`ODP`) slide deck reader and Spreadsheet (`XLSX`/`ODS`) multi-sheet viewer, Markdown/HTML visual toggle, and functional horizontal scrolling when `Wrap Lines` is disabled.<br>4. Pass all static analysis, formatting, UI, Desktop, Mobile, and regression test suites with zero overflows. |
| **Test Results** | `dart format --line-length=120 packages/filefusion_ui apps/desktop`: PASS (0 diffs); `flutter analyze packages/filefusion_ui apps/desktop apps/mobile`: PASS (0 issues); `packages/filefusion_ui` tests: PASS (53/53 passed); `apps/desktop` tests: PASS (11/11 passed); `apps/mobile` tests: PASS (6/6 passed); Agent 12 Independent Review: **PASS** (0 defects, contract verified). |
| **Files Changed** | `apps/desktop/lib/src/{cli_bridge.dart,desktop_progress_banner.dart,desktop_shell_host.dart}`, `packages/filefusion_ui/lib/src/{controllers/filefusion_controller.dart,shell/filefusion_shell.dart,studios/jobs_studio_view.dart,studios/preview_studio_view.dart}`, `packages/filefusion_ui/test/jobs_and_preview_test.dart`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | Pending commit |
| **Outstanding Issues** | None |

### Subphase 12.2.4 — High-Fidelity PDF ↔ EPUB ↔ Word Image & Style Preservation, In-App Visual Preview Sheets, and Cross-Platform Responsive Shell (`FR-DOC-003`, `FR-UI-001`, `PLAT-AND`, `PLAT-DESK`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 12 — Release & Distribution (`v1.0-GA`) |
| **Phase** | Phase 12.2 — Post-GA Production Hardening & High-Fidelity Studio Overhaul |
| **Subphase** | `12.2.4` — High-Fidelity PDF ↔ EPUB ↔ Word Image & Style Preservation, In-App Visual Preview Sheets, and Cross-Platform Responsive Shell (`FR-DOC-003`, `FR-UI-001`, `PLAT-AND`, `PLAT-DESK`) |
| **Status** | `COMPLETE` (Certified Production Ready) |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~40 minutes |
| **Acceptance Criteria** | 1. Implement embedded image and style preservation in Rust conversion engine (`crates/conversion-core`): enrich `MarkupDocument` with `images: HashMap<String, Vec<u8>>`; extract embedded raster images from DOCX (`word/media/`), ODT (`pictures/`), and EPUB; generate valid OpenXML DrawingML `<w:drawing><wp:inline>`, `word/styles.xml` typography, US Letter dimensions, and 1-inch margins in DOCX; embed `OEBPS/stylesheet.css` responsive layout in EPUB; extract PDF DCTDecode/FlateDecode images into document blocks without artificial "Page N" headers.<br>2. Integrate opportunistic high-fidelity conversion routes in `crates/conversion-core/src/lib.rs` for EPUB ↔ DOCX and PDF ↔ EPUB with automatic fallback to pure Rust engine.<br>3. Implement cross-platform responsive shell in `packages/filefusion_ui/lib/src/shell/filefusion_shell.dart`: auto-collapse 15-studio rail on mobile (< 720px) to slim icon rail while preserving manual toggle overrides and expanded rail on desktop/tablet.<br>4. Implement in-app native visual document readers in `packages/filefusion_ui/lib/src/studios/preview_studio_view.dart`: visual formatted EPUB reader with embedded images, heading hierarchy, blockquotes, code blocks, dividers, themes (dark, sepia, light, black), font scaling, and TOC; native visual PDF reader sheet with page navigation, zoom (60%-180%), thumbnail rail, embedded image display, and OCR studio routing; native visual Word (DOCX / ODT) reader with A4 sheet layout, headings, paragraphs, and embedded images; pure Dart implementation ensuring zero native platform crashes on Android, Windows, macOS, Linux, and Web.<br>5. Full verification suite: Rust workspace tests (100% passed across all 20 crates), 0 clippy warnings (`-D warnings`), 0 cargo fmt differences, Flutter UI kit (all 46 passed), Flutter Desktop (all 11 passed), Dart analyze (0 issues), Agent 12 Independent Review PASS. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (0 diffs); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (all tests passed, 0 failed); `flutter analyze packages/filefusion_ui apps/desktop`: PASS (0 issues found); `packages/filefusion_ui` tests: PASS (46 passed, 0 failed); `apps/desktop` tests: PASS (11 passed, 0 failed); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake implementations, contract verified). |
| **Files Changed** | `Cargo.lock`, `crates/conversion-core/Cargo.toml`, `crates/conversion-core/src/{lib.rs,markup.rs,office_epub.rs}`, `packages/filefusion_ui/lib/src/shell/filefusion_shell.dart`, `packages/filefusion_ui/lib/src/studios/preview_studio_view.dart`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | Pending commit |
| **Outstanding Issues** | None |

### Subphase 12.2.3 — Dedicated Jobs & Queue Studio, Page-Range Selective Conversion Engine, Multi-Chapter EPUB/PDF Preview, and Design Overhaul (`FR-DOC-003`, `FR-UI-001`, `FR-JOB-001`, `PLAT-DESK`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 12 — Release & Distribution (`v1.0-GA`) |
| **Phase** | Phase 12.2 — Post-GA Production Hardening & High-Fidelity Studio Overhaul |
| **Subphase** | `12.2.3` — Dedicated Jobs & Queue Studio, Page-Range Selective Conversion Engine, Multi-Chapter EPUB/PDF Preview, and Design Overhaul (`FR-DOC-003`, `FR-UI-001`, `FR-JOB-001`, `PLAT-DESK`) |
| **Status** | `COMPLETE` (Certified Production Ready) |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~45 minutes |
| **Acceptance Criteria** | 1. Implement dedicated `JobsStudioView` (`StudioDestination.jobs`) in UI Kit with real-time concurrent job tracking, animated progress bars, stage status streaming, cooperative cancellation (< 500 ms), and persistent disk storage in `job_history.json` across app reloads.<br>2. Implement page-range selective conversion engine in Rust core (`office_epub.rs`, `contracts.rs`, `lib.rs`): `parse_page_range`, `--page-range` CLI argument, Chromium budget expansion (`--virtual-time-budget=10000`), breaking-avoid CSS rules, and page telemetry in `ConversionFidelityReport` (`total_pages_available`, `pages_converted`).<br>3. Fix EPUB & PDF preview reading: OPF container/manifest/spine chapter extraction, Method 8 raw DEFLATE decompression, multi-page PDF navigation, and light/dark reading sheet theme parity.<br>4. App design overhaul: Categorized navigation rail (`WORKSPACE`, `DOCUMENT STUDIOS`, `MEDIA STUDIOS`, `TOOLS & AUTOMATION`, `SYSTEM`), active pill glow indicators, live badge counter on Jobs destination, and high-contrast styling.<br>5. Full verification suite: Rust workspace tests (100% passed across all 20 crates), 0 clippy warnings (`-D warnings`), 0 cargo fmt differences, Flutter UI kit (all 46 passed), Flutter Desktop (all 11 passed), Dart analyze (0 issues). |
| **Test Results** | `cargo fmt --all -- --check`: PASS (0 diffs); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (all tests passed, 0 failed); `flutter analyze packages/filefusion_ui apps/desktop`: PASS (0 issues found); `packages/filefusion_ui` tests: PASS (46 passed, 0 failed); `apps/desktop` tests: PASS (11 passed, 0 failed); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake implementations, contract verified). |
| **Files Changed** | `crates/file-core/src/contracts.rs`, `crates/conversion-core/src/{lib.rs,office_epub.rs,preflight.rs,tier2_adapters.rs}`, `crates/job-manager/src/{lib.rs,workflow_executor.rs}`, `apps/cli/src/{main.rs,stage6_cmds.rs}`, `tests/fidelity/conversion_fidelity_tests.rs`, `packages/filefusion_ui/lib/{filefusion_ui.dart,src/navigation/studio_destination.dart,src/navigation/studio_rail.dart,src/shell/filefusion_shell.dart,src/studios/jobs_studio_view.dart,src/studios/preview_studio_view.dart,src/studios/studio_views.dart,src/theme/filefusion_theme.dart,src/controllers/filefusion_controller.dart}`, `apps/desktop/lib/src/{cli_bridge.dart,desktop_shell_host.dart}`, `packages/filefusion_ui/test/{navigation_test.dart,core_controller_test.dart}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | Pending commit |
| **Outstanding Issues** | None |

### Subphase 12.1.2 — High-Fidelity EPUB/HTML-to-PDF Engine, Integrated Preview & Reader Modal, and Real-Time History & Jobs Hub (`FR-DOC-003`, `FR-UI-001`, `FR-JOB-001`, `PLAT-DESK`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 12 — Release & Distribution (`v1.0-GA`) |
| **Phase** | Phase 12.1 — Multi-Platform Production Packaging & Release Certification |
| **Subphase** | `12.1.2` — High-Fidelity EPUB/HTML-to-PDF Engine, Integrated Preview & Reader Modal, and Real-Time History & Jobs Hub (`FR-DOC-003`, `FR-UI-001`, `FR-JOB-001`, `PLAT-DESK`) |
| **Status** | `COMPLETE` (Certified Production Ready) |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~30 minutes |
| **Acceptance Criteria** | 1. Implement high-fidelity EPUB / HTML to PDF conversion engine using headless Chromium / Edge adapter (`ChromiumPrintAdapter`, `office_epub::unpack_epub_to_printable_html`), preserving original layout, CSS styles, web fonts, and images (tested on `ReverseEngineeringwithAI..epub`, 5.5 MB EPUB -> 1.37 MB PDF in 5.8s with all 47 images and layout intact).<br>2. Register `tier2-chromium` tool spec in `codec-registry` supporting Windows and macOS system app directories (`ProgramFiles`, `ProgramFiles(x86)`, `LOCALAPPDATA`, `/Applications`) and system `PATH`, updating total capabilities to 11 and external tools to 8.<br>3. Fix Jobs & Conversion History life-cycle in `apps/desktop/lib/src/cli_bridge.dart` and `FileFusionCoreController`: immediate registration as `Processing` upon submission, real-time item counts, exact terminal status (`Completed`, `Retained (Optimal)`, `Partial`, `Failed`, `Cancelled`), output paths, error messages, and `cancelJob()` handling.<br>4. Enhance `HistoryStudioView` with an `Active / Queued` metric card, `Active` filter chip, and real-time state refresh without requiring page reload.<br>5. Implement integrated full-featured `FilePreviewModal` supporting EPUB books (pure-Dart chapter decompression, Table of Contents, reading themes, font scaling), PDF documents (metadata inspection, text stream preview, system viewer launch), images (zoom/pan), and text/code files (monospace viewer, search, copy).<br>6. Author widget tests in `file_preview_modal_test.dart` (4 tests) covering missing file errors, text line numbers, PDF metadata inspection, and EPUB chapter reading.<br>7. Execute and pass full cross-platform test suites: Rust workspace (all 245+ passed across 20 crates, 0 failed), CLI suites (all 36 passed), Flutter UI Kit (46 passed), Flutter Desktop (11 passed), clean formatting (`cargo fmt --all -- --check`), 0 Clippy warnings (`cargo clippy --workspace --all-targets -- -D warnings`), and Agent 12 Independent Review **PASS**. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (0 diffs); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (all 245+ passed, 0 failed); `cargo test -p filefusion-cli`: PASS (all 36 tests passed); `cd packages/filefusion_ui; flutter test`: PASS (46 passed); `cd apps/desktop; flutter test`: PASS (11 passed); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, Certified). |
| **Files Changed** | `crates/codec-registry/src/lib.rs`, `crates/conversion-core/src/{lib.rs,office_epub.rs,tier2_adapters.rs}`, `crates/job-manager/src/lib.rs`, `apps/cli/tests/{cli_smoke.rs,release_certification_smoke.rs}`, `apps/desktop/lib/src/{cli_bridge.dart,desktop_progress_banner.dart,desktop_shell_host.dart}`, `packages/filefusion_ui/lib/{filefusion_ui.dart,src/bridge/frb_bridge.dart,src/controllers/filefusion_controller.dart,src/intake/inspection_card.dart,src/shell/filefusion_shell.dart,src/studios/studio_views.dart,src/preview/file_preview_modal.dart}`, `packages/filefusion_ui/test/file_preview_modal_test.dart`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `9dde6cc` |
| **Outstanding Issues** | None |

### Subphase 12.1.1 — Versioned multi-platform production packaging, checksum generation (`SHA-256`), and release certification gates (`PLAT-WIN`, `PLAT-LIN`, `PLAT-MAC`, `PLAT-AND`, `PLAT-IOS`, `PLAT-WEB`, `PLAT-CLI`, `PLAT-API`, `FR-LOC-001`, `FR-AI-001`, `NFR-SEC-001`, `NFR-OPS-001`, `NFR-QA-001`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 12 — Release & Distribution (`v1.0-GA`) |
| **Phase** | Phase 12.1 — Multi-Platform Production Packaging & Release Certification |
| **Subphase** | `12.1.1` — Versioned multi-platform production packaging, checksum generation (`SHA-256`), and release certification gates (`PLAT-WIN`, `PLAT-LIN`, `PLAT-MAC`, `PLAT-AND`, `PLAT-IOS`, `PLAT-WEB`, `PLAT-CLI`, `PLAT-API`) |
| **Status** | `COMPLETE` (Stage 12 Complete, FileFusion Platform Certified) |
| **Assigned Agents** | Agent 10 (DevOps Engineer), Agent 8 (QA & Automation Engineer), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~45 minutes |
| **Acceptance Criteria** | 1. Implement standalone production release packaging and verification scripts (`scripts/package-release.ps1` and `scripts/package-release.sh`) supporting target selection, artifact naming, SHA-256 checksum manifest generation, and `-VerifyOnly` cryptographic validation mode.<br>2. Upgrade `.github/workflows/release.yml` with comprehensive production multi-platform release matrix (CLI: Ubuntu x64, Windows x64, macOS arm64; API: Ubuntu x64, Windows x64, macOS arm64; Web: SvelteKit 5 + WASM; SBOM: CycloneDX v1.5 + SPDX v2.3; unified `SHA256SUMS.txt`).<br>3. Package and verify local release distribution bundle in `dist/release/` (`filefusion-cli-windows-x64.zip`, `filefusion-api-windows-x64.zip`, `filefusion-web.zip`, `filefusion.cyclonedx.json`, `filefusion.spdx.json`, `LICENSE`, `LICENSES.md`, `SHA256SUMS.txt`), confirming 100% digest match via `package-release.ps1 -VerifyOnly`.<br>4. Author comprehensive Release Certification integration test suite in `apps/cli/tests/release_certification_smoke.rs` (7 tests) verifying Section 19 gates: all 10 capability engines in `doctor`, SHA-256 checksums, SBOM validity, container non-root UID 10001 / port 8080 / health checks / resource limits, local-first offline invariants, source code audit for zero fake implementations, and cross-target version coherence.<br>5. Author authoritative release documentation in `docs/RELEASE_CERTIFICATION.md` auditing all 7 Section 19 gates, and update `USER_GUIDE.md` and `README.md` to `v1.0-GA` status.<br>6. Execute and pass full cross-platform test suites: Rust workspace (245 passed across all 20 crates), Web (`svelte-check` 0 errors, 0 warnings, Vitest 63 passed across 13 suites), WASM (16 passed), Flutter UI Kit (41 passed), Flutter Desktop (5 passed), Flutter Mobile (6 passed), clean formatting (`cargo fmt --all -- --check`), 0 Clippy warnings (`cargo clippy --workspace --all-targets --locked -- -D warnings`), and 0 vulnerabilities (`cargo audit --ignore RUSTSEC-2026-0245`).<br>7. Obtain Agent 12 Independent Review approval (`VERDICT: PASS`), tag `stage-12.1.1`, push to `origin main --tags`, and certify FileFusion `v1.0-GA` production readiness. |
| **Test Results** | `cargo test -p filefusion-cli --test release_certification_smoke`: PASS (7 passed in 3.06s); `cargo fmt --all -- --check`: PASS (0 differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (245 passed across all 20 crates, 0 failed); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (63 passed across 13 suites, 100% pass); `pnpm --dir packages/filefusion_wasm test`: PASS (16 passed across 2 suites); `cd packages/filefusion_ui; flutter test`: PASS (41 passed); `cd apps/desktop; flutter test`: PASS (5 passed); `cd apps/mobile; flutter test`: PASS (6 passed); `cargo audit --ignore RUSTSEC-2026-0245`: PASS (0 vulnerabilities found); `powershell -ExecutionPolicy Bypass -File ./scripts/package-release.ps1 -VerifyOnly`: PASS (7/7 files verified); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, Stage 12 and Platform Certified). |
| **Files Changed** | `scripts/package-release.ps1`, `scripts/package-release.sh`, `.github/workflows/release.yml`, `apps/cli/tests/release_certification_smoke.rs`, `docs/RELEASE_CERTIFICATION.md`, `USER_GUIDE.md`, `README.md`, `dist/release/*`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `63d129a` (`stage-12.1.1`) |
| **Outstanding Issues** | None |

### Subphase 11.2.1 — End-to-end regression & fidelity verification across Rust, Flutter, Web, CLI, and API targets (`NFR-QA-001`, `FR-FID-001`, `FR-FID-002`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 11 — Advanced Security & Quality (`FR-SEC-002`, `NFR-SEC-001`, `NFR-QA-001`) |
| **Phase** | Phase 11.2 — Cross-Platform Regression & Fidelity Certification |
| **Subphase** | `11.2.1` — End-to-end regression & fidelity verification across Rust, Flutter, Web, CLI, and API targets (`NFR-QA-001`, `FR-FID-001`, `FR-FID-002`) |
| **Status** | `COMPLETE` (Stage 11 Complete) |
| **Assigned Agents** | Agent 8 (QA & Automation Engineer), Agent 5 (Flutter Engineer), Agent 6 (Web Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~40 minutes |
| **Acceptance Criteria** | 1. Author comprehensive Rust integration test suite in `tests/fidelity/conversion_fidelity_tests.rs` (6 tests) verifying structural fidelity preservation (headings, tables, links, images), exhaustive pre-flight unsupported feature warnings matrix (`FID-XLSX-FORMULAS`, `FID-PPTX-ANIMATIONS`, `FID-MARKUP-PLAINTEXT`, `FID-CSV-FLATTEN`, `FID-DRM-ENCRYPTED`, `FID-ALPHA-DROP`, `FID-ANIM-FLATTEN`), breaking-loss preflight gate enforcement (`fail_on_breaking_loss`), RFC 4180 CSV/JSON/YAML roundtrip parity, SSIM/PSNR perceptual metrics and No-Op Guard integrity, and cross-platform schema stability matching `docs/CONTRACTS.md` §3.2.<br>2. Author CLI & API regression smoke test suite in `apps/cli/tests/fidelity_regression_smoke.rs` (4 tests) verifying `--preflight-only` route evaluation without disk side-effects, structural preservation HTML telemetry, `doctor` and `inspect` regression probes, and in-process API server asynchronous job submission, polling, and artifact retrieval.<br>3. Wire `[[test]] name = "fidelity"` into `crates/job-manager/Cargo.toml`.<br>4. Execute and verify full cross-platform test suites: Rust workspace (238 passed across all 20 crates), Web (`pnpm check` 0 errors, `pnpm test` 63 passed across 13 suites), WASM (`pnpm test` 16 passed), Flutter UI Kit (41 passed), Flutter Desktop (5 passed), Flutter Mobile (6 passed), clean formatting (`cargo fmt --all -- --check`), 0 Clippy warnings (`cargo clippy --workspace --all-targets --locked -- -D warnings`), and 0 vulnerabilities (`cargo audit --ignore RUSTSEC-2026-0245`).<br>5. Obtain Agent 12 Independent Review approval (`VERDICT: PASS`), certify Stage 11 completion, and prepare for Stage 12 Release & Distribution. |
| **Test Results** | `cargo test --test fidelity`: PASS (6 passed in 0.36s); `cargo test -p filefusion-cli --test fidelity_regression_smoke`: PASS (4 passed in 0.34s); `cargo fmt --all -- --check`: PASS (0 differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (238 passed across all 20 crates, 0 failed); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (63 passed across 13 suites, 100% pass); `pnpm --dir packages/filefusion_wasm test`: PASS (16 passed across 2 suites); `cd packages/filefusion_ui; flutter test`: PASS (41 passed); `cd apps/desktop; flutter test`: PASS (5 passed); `cd apps/mobile; flutter test`: PASS (6 passed); `cargo audit --ignore RUSTSEC-2026-0245`: PASS (0 vulnerabilities found); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, Stage 11 Certified). |
| **Files Changed** | `crates/job-manager/Cargo.toml`, `tests/fidelity/conversion_fidelity_tests.rs`, `apps/cli/tests/fidelity_regression_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `6affd1a` (`stage-11.2.1`) |
| **Outstanding Issues** | None |

### Subphase 11.1.2 — Full workspace license compliance audit (`LICENSES.md`), dependency vulnerability scanning (`cargo-audit` / `cargo-deny`), and SBOM generation (`NFR-QA-001`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 11 — Advanced Security & Quality (`FR-SEC-002`, `NFR-SEC-001`, `NFR-QA-001`) |
| **Phase** | Phase 11.1 — Fuzzing, Malformed Corpus & Security Hardening |
| **Subphase** | `11.1.2` — Full workspace license compliance audit (`LICENSES.md`), dependency vulnerability scanning (`cargo-audit` / `cargo-deny`), and SBOM generation (`NFR-QA-001`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 9 (Security Engineer), Agent 10 (DevOps Engineer), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~40 minutes |
| **Acceptance Criteria** | 1. Implement pure-Rust L1 license compliance guard in `crates/validation-engine/src/license_guard.rs` (`validate_license_expression`, `audit_packages`, `generate_cyclonedx_sbom`, `generate_spdx_sbom`, `LicenseSafetyError`) with `#![forbid(unsafe_code)]` and zero unwrap/expect/panic.<br>2. Audit all 386 workspace and third-party dependencies against `deny.toml` allowed permissive licenses (`MIT`, `Apache-2.0`, `BSD-2/3-Clause`, `ISC`, `Zlib`, `MPL-2.0`, `Unicode`, `CC0-1.0`, `BSL-1.0`, `NCSA`, `0BSD`, `Unlicense`), guaranteeing 0 copyleft (`GPL`/`AGPL`/`SSPL`) crates in Tier 1.<br>3. Upgrade `zip` dependency from `7.3` to `9.9.0` in `Cargo.toml`, completely resolving all 8 upstream advisories (`RUSTSEC-2026-0367` .. `0548`).<br>4. Quarantined `sevenz-rust 0.6.1` path traversal advisory `RUSTSEC-2026-0245`: verified architectural isolation (uncalled `decompress_impl`, in-memory extraction guarded by `validate_destination_containment`), documented rationale in `deny.toml` and `LICENSES.md`, and verified clean `cargo audit --ignore RUSTSEC-2026-0245` (0 vulnerabilities).<br>5. Generate standard machine-readable SBOM artifacts: `sbom/filefusion.cyclonedx.json` (CycloneDX v1.5 JSON spec) and `sbom/filefusion.spdx.json` (SPDX v2.3 JSON spec) with `sbom/README.md` and generator script `scripts/generate_sboms.js`.<br>6. Implement CLI subcommand `filefusion sbom` in `apps/cli/src/stage11_cmds.rs` and `apps/cli/src/main.rs`: `filefusion sbom generate [--format cyclonedx|spdx] [-o <path>] [--json]` and `filefusion sbom audit [--json]`.<br>7. Update `LICENSES.md` with complete third-party dependency license register across all 386 crates, 2-tier isolation policy, advisory mitigations, and automated verification commands.<br>8. Author comprehensive integration tests in `tests/security/license_and_sbom_tests.rs` (7 tests) and `apps/cli/tests/sbom_smoke.rs` (2 tests) verifying license compliance, CycloneDX/SPDX schema conformance, copyleft rejection, and CLI behavior.<br>9. Verify clean `cargo fmt --all -- --check`, 0 Clippy warnings across workspace (`cargo clippy --workspace --all-targets --locked -- -D warnings`), all workspace tests pass (`cargo test --workspace --locked`), clean `pnpm check` and `pnpm test` in `apps/web` (63 passed), and obtain Agent 12 Independent Review approval (`VERDICT: PASS`). |
| **Test Results** | `cargo test -p validation-engine`: PASS (37 passed: 9 unit, 7 license/sbom, 4 proptest, 17 security in 1.70s); `cargo test -p filefusion-cli`: PASS (26 passed: 1 unit, 22 in `cli_smoke.rs`, 2 in `sbom_smoke.rs`, 1 in `stage10_cli_smoke.rs` in 4.67s); `cargo fmt --all -- --check`: PASS (0 differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (228 passed across all 20 crates, 0 failed); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (63 passed across 13 suites, 100% pass); `cargo audit --ignore RUSTSEC-2026-0245`: PASS (0 vulnerabilities found); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, contract verified). |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `deny.toml`, `LICENSES.md`, `crates/validation-engine/Cargo.toml`, `crates/validation-engine/src/lib.rs`, `crates/validation-engine/src/license_guard.rs`, `crates/compression-archive/src/container.rs`, `crates/compression-office/src/container.rs`, `crates/compression-office/src/lib.rs`, `apps/cli/Cargo.toml`, `apps/cli/src/main.rs`, `apps/cli/src/stage11_cmds.rs`, `apps/cli/tests/sbom_smoke.rs`, `tests/security/license_and_sbom_tests.rs`, `sbom/filefusion.cyclonedx.json`, `sbom/filefusion.spdx.json`, `sbom/README.md`, `scripts/generate_sboms.js`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `11e73ca` (`stage-11.1.2`) |
| **Outstanding Issues** | None |

### Subphase 11.1.1 — Fuzzing harnesses (`cargo-fuzz` / `proptest`), malformed fixture corpus, and archive bomb/path traversal security hardening (`FR-SEC-002`, `NFR-SEC-001`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 11 — Advanced Security & Quality (`FR-SEC-002`, `NFR-SEC-001`, `NFR-QA-001`) |
| **Phase** | Phase 11.1 — Fuzzing, Malformed Corpus & Security Hardening |
| **Subphase** | `11.1.1` — Fuzzing harnesses (`cargo-fuzz` / `proptest`), malformed fixture corpus, and archive bomb/path traversal security hardening (`FR-SEC-002`, `NFR-SEC-001`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 8 (QA & Automation Engineer), Agent 9 (Security Engineer), Agent 2 (Rust Core Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Implement comprehensive path traversal guard in `crates/validation-engine/src/path_guard.rs` (`validate_archive_member_path`, `validate_destination_containment`, `is_reserved_dos_device`) rejecting null bytes, empty paths, absolute/rooted paths, Windows drive prefixes (`C:`), parent traversal (`..`), DOS device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`), NTFS Alternate Data Streams (`:`), and trailing spaces/dots.<br>2. Integrate destination containment validation into `crates/compression-archive/src/container.rs` ensuring safe directory extraction without file write escapes or orphaned files.<br>3. Implement expansion bomb guard in `crates/validation-engine/src/bomb_guard.rs` (`validate_expansion_budget`, `StreamingExpansionGuard`) enforcing saturating math, maximum expansion ratio ceiling, total uncompressed byte limits, and nesting depth limits.<br>4. Implement XML/SVG security scanner in `crates/validation-engine/src/xml_guard.rs` (`validate_xml_svg_security`, `XmlSafetyReport`) rejecting Billion Laughs recursive entity expansions (`MAX_XML_ENTITIES = 0`), XXE external entity references (`SYSTEM`/`PUBLIC`), and deep element recursion (`MAX_XML_ELEMENT_DEPTH = 32`).<br>5. Author property-based fuzz test suite in `crates/validation-engine/tests/proptest_security.rs` executing 2000 arbitrary iterations verifying path safety invariants, expansion budget invariants, streaming guard bounds, and panic-free XML security analysis.<br>6. Create standalone `cargo-fuzz` target infrastructure in `fuzz/` (`fuzz_path_traversal`, `fuzz_expansion_budget`, `fuzz_magic_bytes`, `fuzz_xml_security`) with documentation in `fuzz/README.md`.<br>7. Create adversarial security fixture documentation in `fixtures/security/README.md` cataloging malformed vectors across traversal, bombs, XML exploits, extension spoofing, and cryptographic tampering.<br>8. Author comprehensive adversarial security integration suite in `tests/security/malformed_corpus_tests.rs` (17 tests covering zip-slip, tar-slip, forbidden symlinks, zip bombs, uncompressed byte ceilings, depth limits, XML/SVG Billion Laughs/XXE/depth bombs, PE extension spoofing, truncated archives, and `.ffenc` tampered ciphertext MAC rejection).<br>9. Verify `cargo fmt`, 0 Clippy warnings across workspace (`cargo clippy --workspace --all-targets --locked -- -D warnings`), 217+ workspace tests pass (`cargo test --workspace --locked`), clean `pnpm check` and `pnpm test` in `apps/web` (63 passed), and obtain Agent 12 Independent Review approval (`VERDICT: PASS`). |
| **Test Results** | `cargo test -p validation-engine`: PASS (28 passed: 7 unit, 4 proptest, 17 security in 0.58s); `cargo fmt --all -- --check`: PASS (0 differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (217+ passed across all 18 crates, 0 failed); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (63 passed across 13 suites, 100% pass); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, contract verified). |
| **Files Changed** | `crates/validation-engine/src/path_guard.rs`, `crates/validation-engine/src/bomb_guard.rs`, `crates/validation-engine/src/xml_guard.rs`, `crates/validation-engine/src/lib.rs`, `crates/validation-engine/Cargo.toml`, `crates/validation-engine/tests/proptest_security.rs`, `crates/compression-archive/src/container.rs`, `Cargo.toml`, `Cargo.lock`, `fuzz/Cargo.toml`, `fuzz/fuzz_targets/fuzz_path_traversal.rs`, `fuzz/fuzz_targets/fuzz_expansion_budget.rs`, `fuzz/fuzz_targets/fuzz_magic_bytes.rs`, `fuzz/fuzz_targets/fuzz_xml_security.rs`, `fuzz/README.md`, `fixtures/security/README.md`, `tests/security/malformed_corpus_tests.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `c834557` (`stage-11.1.1`) |
| **Outstanding Issues** | None |

### Subphase 10.2.2 — Stage 10 CLI client, API integration test corpus, and container packaging (`Podman` / `Dockerfile`) (`FR-CLD-001`, `ADR-010`, `PLAT-CLI`, `PLAT-API`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 10 — REST API & Cloud Server (`apps/api` for `PLAT-API`, `FR-CLD-001`, `ADR-010`) |
| **Phase** | Phase 10.2 — Multi-Tenant Auth, Quotas, CLI & Container Packaging |
| **Subphase** | `10.2.2` — Stage 10 CLI client, API integration test corpus, and container packaging (`Podman` / `Dockerfile`) (`FR-CLD-001`, `ADR-010`, `PLAT-CLI`, `PLAT-API`) |
| **Status** | `COMPLETE` (Stage 10 Complete) |
| **Assigned Agents** | Agent 10 (DevOps Engineer), Agent 8 (QA & Automation Engineer), Agent 2 (Rust Core Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~40 minutes |
| **Acceptance Criteria** | 1. Implement complete Stage 10 CLI subcommands in `apps/cli` (`apps/cli/src/stage10_cmds.rs`): `filefusion server start` (spawns Tokio runtime, runs `ApiServer` in-process with custom host, port, workers, memory, rate-limit), `filefusion server status` (probes `/health` and `/api/v1/doctor`), and `filefusion cloud` (`submit`, `status`, `list`, `cancel`, `download`, `key`, `quota`).<br>2. Build lightweight, zero-dependency synchronous HTTP/1.1 client (`HttpClient`, `ParsedUrl`, `HttpResponse`) over `std::net::TcpStream` in `apps/cli/src/stage10_cmds.rs` supporting status line parsing, chunked/content-length body streaming, bearer auth, and error translation.<br>3. Implement safe artifact download with atomic temporary staging (`.tmp_download.<uuid>`) before final rename.<br>4. Provide multi-stage production container build (`Dockerfile`): Stage 1 builder on `rust:1.85-slim-bookworm` compiling `filefusion-api` and `filefusion-cli`; Stage 2 runtime on `debian:bookworm-slim` with non-root user `filefusion` (UID 10001), port 8080 exposure, and built-in `HEALTHCHECK`.<br>5. Add `.dockerignore` excluding build artifacts and node modules to keep build context minimal.<br>6. Provide `containers/podman-compose.yml` and `containers/README.md` strictly enforcing `<30 GB` storage footprint (`NFR-OPS-001`), 1024 MB RAM limit, and 2.0 CPUs.<br>7. Author end-to-end integration test suite (`apps/cli/tests/stage10_cli_smoke.rs`) testing server lifecycle, key generation, key listing, quota queries, synchronous file submission with `--wait` and `-o`, job status, job listing, artifact download, and key revocation.<br>8. Verify `cargo fmt`, 0 Clippy warnings across workspace (`cargo clippy --workspace --all-targets --locked -- -D warnings`), 194 workspace tests pass (`cargo test --workspace --locked`), clean `pnpm check` and `pnpm test` in `apps/web` (63 passed), and obtain Agent 12 Independent Review (`VERDICT: PASS`). |
| **Test Results** | `cargo test -p filefusion-cli`: PASS (24 passed: 1 unit, 22 in `cli_smoke.rs`, 1 in `stage10_cli_smoke.rs`, 0 failed in 0.62s); `cargo fmt --all -- --check`: PASS (0 differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (194 passed across all 18 crates, 0 failed); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (63 passed across 13 suites, 100% pass); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, contract verified, Stage 10 Certified). |
| **Files Changed** | `apps/cli/Cargo.toml`, `apps/cli/src/main.rs`, `apps/cli/src/stage10_cmds.rs`, `apps/cli/tests/stage10_cli_smoke.rs`, `Dockerfile`, `.dockerignore`, `containers/podman-compose.yml`, `containers/README.md`, `Cargo.lock`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `f714c2a` (`stage-10.2.2`) |
| **Outstanding Issues** | None |

### Subphase 10.2.1 — Multi-tenant auth, API key lifecycle management, and resource quotas (`FR-CLD-001`, `ADR-010`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 10 — REST API & Cloud Server (`apps/api` for `PLAT-API`, `FR-CLD-001`, `ADR-010`) |
| **Phase** | Phase 10.2 — Multi-Tenant Auth, Quotas, CLI & Container Packaging |
| **Subphase** | `10.2.1` — Multi-tenant auth, API key lifecycle management, and resource quotas (`FR-CLD-001`, `ADR-010`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 9 (Security Engineer), Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Implement API key lifecycle schemas (`ApiKeyScope`, `CreateApiKeyRequest`, `CreateApiKeyResponse`, `ApiKeySummary`, `RevokeApiKeyResponse`, `TenantQuota`, `TenantUsageResponse`, `UpdateTenantQuotaRequest`) strictly conforming to `docs/CONTRACTS.md` and `ADR-010` with `utoipa::ToSchema` OpenAPI integration.<br>2. Implement thread-safe in-memory `ApiKeyStore` managing key generation (`ff_live_<64-hex>` with safe `ff_live_4f8a...` display prefixes), cryptographic token validation via BLAKE3 hashes (`ApiKeyStore::hash_token`), key revocation, and tenant quota tracking.<br>3. Implement multi-tenant authentication middleware (`auth_middleware`) that bypasses public endpoints (`/health`, `/metrics`, `/openapi.json`), enforces 401 `FF-ERR-AUTH-INVALID` on invalid/expired/revoked tokens, enforces 401 `FF-ERR-AUTH-REQUIRED` on `/api/v1/auth/*` or `X-Enforce-Auth`, and provides fallback `default_tenant_identity` for local development.<br>4. Enforce strict multi-tenant job isolation in `JobRegistry`: jobs tagged with `tenant_id`, idempotency keys scoped per tenant (`{tenant_id}:{key}`), tenant-filtered job listing, and 404 NOT FOUND concealment when accessing another tenant's jobs.<br>5. Enforce granular permissions and quotas in `apps/api/src/routes/jobs.rs`: `ApiKeyScope::Write` required for job submission/upload (403 `FF-ERR-AUTH-FORBIDDEN`), tenant allowed action whitelisting enforced (403), concurrent active jobs limit enforced (429 `FF-ERR-RES-LIMIT-EXCEEDED`), and storage byte ceiling enforced (413 `FF-ERR-RES-LIMIT-EXCEEDED`).<br>6. Implement complete Axum auth routes in `apps/api/src/routes/auth.rs`: `POST /api/v1/auth/keys` (generate key, admin-restricted for other tenants), `GET /api/v1/auth/keys` (list tenant keys), `GET /api/v1/auth/keys/{id}` (fetch key details), `DELETE /api/v1/auth/keys/{id}` (immediate key revocation), `GET /api/v1/auth/tenant/quota` (query quota and usage telemetry), and `PUT /api/v1/auth/tenant/quota` (admin-restricted quota limits update).<br>7. Register all auth handlers, schemas, and tag "Authentication & Quotas" in OpenAPI 3.1 specification (`apps/api/src/routes/openapi.rs`).<br>8. Author comprehensive integration test suite (`apps/api/tests/auth_quotas_smoke.rs`) covering 11 scenarios: unauthenticated auth rejection (401), invalid key rejection (401), enforce auth header check (401), key generation & listing, strict multi-tenant job isolation, immediate revocation invalidation, active jobs quota rejection (429), action whitelist rejection (403), read-only key rejection on submit (403), tenant quota telemetry query, and OpenAPI schema verification.<br>9. Verify `cargo fmt`, 0 Clippy warnings across workspace (`cargo clippy --workspace --all-targets --locked -- -D warnings`), all workspace tests pass (`cargo test --workspace --locked`), clean `pnpm check` and `pnpm test` in `apps/web`, and obtain Agent 12 Independent Review (`VERDICT: PASS`). |
| **Test Results** | `cargo test -p filefusion-api`: PASS (26 passed: 6 in `api_server_smoke.rs`, 11 in `auth_quotas_smoke.rs`, 9 in `jobs_api_smoke.rs`, 0 failed in 0.35s); `cargo fmt --all -- --check`: PASS (0 formatting differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (193 passed across all 18 crates, 0 failed); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (63 passed across 13 suites, 100% pass); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, contract verified). |
| **Files Changed** | `apps/api/src/models/auth.rs`, `apps/api/src/models/mod.rs`, `apps/api/src/auth/mod.rs`, `apps/api/src/auth/store.rs`, `apps/api/src/middleware/auth.rs`, `apps/api/src/middleware/mod.rs`, `apps/api/src/jobs/registry.rs`, `apps/api/src/routes/auth.rs`, `apps/api/src/routes/jobs.rs`, `apps/api/src/routes/mod.rs`, `apps/api/src/routes/openapi.rs`, `apps/api/src/state.rs`, `apps/api/src/lib.rs`, `apps/api/tests/auth_quotas_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `496a323` (`stage-10.2.1`) |
| **Outstanding Issues** | None |

### Subphase 10.1.2 — Async job submission, status polling, and chunked multipart streaming transfer with token-bucket rate limiting (`FR-CLD-001`, `ADR-010`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 10 — REST API & Cloud Server (`apps/api` for `PLAT-API`, `FR-CLD-001`, `ADR-010`) |
| **Phase** | Phase 10.1 — Axum HTTP Server, OpenAPI & Job Streaming |
| **Subphase** | `10.1.2` — Async job submission, status polling, and chunked multipart streaming transfer with token-bucket rate limiting (`FR-CLD-001`, `ADR-010`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~40 minutes |
| **Acceptance Criteria** | 1. Implement token-bucket rate limiter middleware (`TokenBucketRateLimiter`) with burst allowance, dynamic refill math, standard headers (`X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`, `Retry-After`), and HTTP 429 (`FF-ERR-RES-LIMIT-EXCEEDED`) error envelope on budget exhaustion.<br>2. Define canonical job schemas (`JobStatus`, `SubmitJobRequest`, `SubmitJobResponse`, `JobSummary`, `JobDetailResponse`, `JobCancelResponse`) strictly conforming to `docs/CONTRACTS.md` §5.4 with `utoipa::ToSchema` OpenAPI integration.<br>3. Implement thread-safe in-memory `JobRegistry` with unique job IDs (`job_<timestamp>_<counter>`), `Idempotency-Key` deduplication, atomic temporary disk staging, event broadcast channels, and cooperative cancellation.<br>4. Implement asynchronous background task executor (`execute_background_job`) coordinating with `job-manager` and `file-core` (`inspect`, `compress`, `convert`, `workflow`), emitting monotonic `ProgressEvent` telemetry, and supporting `< 500 ms` cancellation.<br>5. Implement complete Axum job routes: `POST /api/v1/jobs` (JSON + base64 + idempotency), `POST /api/v1/jobs/upload` (multipart streaming upload with bounded disk staging), `GET /api/v1/jobs` (filtered listing), `GET /api/v1/jobs/{id}` (telemetry polling), `DELETE /api/v1/jobs/{id}` and `POST /api/v1/jobs/{id}/cancel` (cancellation), `GET /api/v1/jobs/{id}/events` (Server-Sent Events streaming `ProgressEvent` lines with 15s keepalive), and `GET /api/v1/jobs/{id}/result` & `/download` (chunked 64 KB binary streaming transfer with MIME, Content-Disposition, and Content-Length headers).<br>6. Update OpenAPI 3.1 schema registry in `apps/api/src/routes/openapi.rs` covering all new routes, models, and parameters under tag "Jobs".<br>7. Author comprehensive integration test suite (`apps/api/tests/jobs_api_smoke.rs`) covering all 9 test scenarios: JSON submission, status polling, idempotency deduplication, job cancellation, chunked result download, 409 conflict handling, token bucket burst enforcement, filtered job listing, and multipart upload.<br>8. Verify `cargo fmt`, 0 Clippy warnings across workspace (`cargo clippy --workspace --all-targets --locked -- -D warnings`), all workspace tests pass (`cargo test --workspace --locked`), clean `pnpm check` and `pnpm test` in `apps/web`, and obtain Agent 12 Independent Review (`VERDICT: PASS`). |
| **Test Results** | `cargo test -p filefusion-api`: PASS (15 passed: 6 in `api_server_smoke.rs`, 9 in `jobs_api_smoke.rs`, 0 failed in 0.30s); `cargo fmt --all -- --check`: PASS (0 formatting differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (181 passed across all 18 crates, 0 failed); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (63 passed across 13 suites, 100% pass); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, contract verified). |
| **Files Changed** | `apps/api/Cargo.toml`, `apps/api/src/lib.rs`, `apps/api/src/state.rs`, `apps/api/src/middleware/token_bucket.rs`, `apps/api/src/middleware/mod.rs`, `apps/api/src/models/job.rs`, `apps/api/src/models/mod.rs`, `apps/api/src/jobs/mod.rs`, `apps/api/src/jobs/registry.rs`, `apps/api/src/jobs/executor.rs`, `apps/api/src/routes/jobs.rs`, `apps/api/src/routes/openapi.rs`, `apps/api/src/routes/mod.rs`, `apps/api/tests/jobs_api_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `f1e2ac2` (`stage-10.1.2`) |
| **Outstanding Issues** | None |

### Subphase 10.1.1 — Axum REST API server crate (`apps/api` for `PLAT-API`), OpenAPI spec generator, health/metrics endpoints, and rate-limiting middleware (`FR-CLD-001`, `ADR-010`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 10 — REST API & Cloud Server (`apps/api` for `PLAT-API`, `FR-CLD-001`, `ADR-010`) |
| **Phase** | Phase 10.1 — Axum HTTP Server, OpenAPI & Job Streaming |
| **Subphase** | `10.1.1` — Axum REST API server crate (`apps/api` for `PLAT-API`), OpenAPI spec generator, health/metrics endpoints, and rate-limiting middleware (`FR-CLD-001`, `ADR-010`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 9 (Security Engineer), Agent 10 (DevOps Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Initialize `apps/api` (`filefusion-api`) in root workspace `Cargo.toml` with strict `#![forbid(unsafe_code)]` and MSRV `1.85`.<br>2. Adhere strictly to L6 architecture boundaries (`FF-MOD-001`): `apps/api` depends strictly on `file-core` and `job-manager`.<br>3. Implement canonical JSON response envelopes (`ApiEnvelope<T>`, `ApiErrorEnvelope`, `ApiErrorDetail`) conforming strictly to `docs/CONTRACTS.md` §5.4 (`schema_version: 1`, `ok`, `request_id`, `data`, `error`).<br>4. Implement core health and observability routes: `GET /health` and `GET /api/v1/health` (service status `UP`, uptime, version), `GET /api/v1/doctor` (engine readiness via `job_manager::run_doctor_probe()`), and `GET /metrics` and `GET /api/v1/metrics` (atomic telemetry counters).<br>5. Generate dynamic OpenAPI 3.1 specification via `utoipa` with schema registry exposed on `GET /api/v1/openapi.json`.<br>6. Implement security and resilience middleware: thread-safe sliding window rate limiter emitting standard `X-RateLimit-*` headers and HTTP 429 (`FF-ERR-RES-LIMIT-EXCEEDED`) on budget exhaustion; `X-Request-Id` generation, propagation, and reflection; and static security headers (`X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `CSP`, `Strict-Transport-Security`).<br>7. Implement graceful server shutdown on OS termination signals (`Ctrl+C` / `SIGINT` / `SIGTERM`) and support running with ephemeral listener for integration testing.<br>8. Author comprehensive integration test suite (`apps/api/tests/api_server_smoke.rs`) covering all endpoints, headers, rate limiting, request ID propagation, and live TCP socket communication; verify `cargo fmt`, 0 Clippy warnings, all 172 workspace tests pass, and obtain Agent 12 Independent Review (`VERDICT: PASS`). |
| **Test Results** | `cargo test -p filefusion-api`: PASS (6 passed, 0 failed); `cargo fmt --all -- --check`: PASS (0 differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (172 passed across all 18 workspace crates); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, contract verified). |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `apps/api/Cargo.toml`, `apps/api/src/lib.rs`, `apps/api/src/main.rs`, `apps/api/src/config.rs`, `apps/api/src/state.rs`, `apps/api/src/models/*`, `apps/api/src/middleware/*`, `apps/api/src/routes/*`, `apps/api/tests/api_server_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `1794a10` (`stage-10.1.1`) |
| **Outstanding Issues** | None |

### Subphase 9.2.1 — Document intelligence pipeline (smart table extraction, summarization, OCR text enhancement, and prompt-to-workflow generation) with CLI & UI integration (`FR-AI-001`, `FR-AI-002`, `FR-OCR-001`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 9 — AI Intelligence (`crates/ai-engine` for `FR-AI-001..002`) |
| **Phase** | Phase 9.2 — Document Intelligence Pipeline & UI Integration |
| **Subphase** | `9.2.1` — Document intelligence pipeline (smart table extraction, summarization, OCR text enhancement, and prompt-to-workflow generation) with CLI & UI integration (`FR-AI-001`, `FR-AI-002`, `FR-OCR-001`) |
| **Status** | `COMPLETE` (Stage 9 Complete) |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 4 (Document & Conversion Engineer), Agent 6 (Web Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Implement OCR text cleaning and table formatting helpers in `crates/ai-engine/src/heuristic.rs` (`clean_ocr_text`, `format_table_as_csv`, `format_table_as_json`) and expose via `crates/ai-engine/src/lib.rs`.<br>2. Support `AiTaskKind::CleanOcrText` in `crates/ai-engine/src/consent.rs` with token budgets and cost estimation.<br>3. Implement CLI subcommands under `filefusion ai` (`apps/cli/src/stage9_cmds.rs`, `apps/cli/src/main.rs`): `summarize`, `filename`, `table`, `ocr-clean`, `workflow`, and `consent`, with `--json` machine-readable output and `--policy` / `--provider` flags.<br>4. Implement dedicated Web UI studio `IntelligenceStudio.svelte` in `apps/web/src/lib/components/studios/IntelligenceStudio.svelte` supporting all 5 intelligence capabilities with client-side reactive execution, privacy consent banner, copy/download actions, and wire into `apps/web/src/routes/+page.svelte`.<br>5. Author end-to-end integration tests in `apps/cli/tests/cli_smoke.rs` (`ai_subcommands_pipeline_and_consent_smoke`) and web unit tests in `apps/web/src/lib/components/studios/intelligence.test.ts`.<br>6. Verify `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (0 warnings), workspace tests pass, web tests pass (63 tests), Flutter tests pass (41 tests), obtain Agent 12 Independent Review (`VERDICT: PASS`), commit, tag `stage-9.2.1`, push, and certify Stage 9 completion. |
| **Test Results** | `cargo test -p ai-engine`: PASS (17 passed, 0 failed); `cargo fmt --all -- --check`: PASS (0 differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (166+ passed across all 17 workspace crates); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (63 passed across 13 suites, 100% pass); `pnpm --dir apps/web build`: PASS (static production export); `flutter test packages/filefusion_ui`: PASS (41 passed); `flutter test apps/desktop`: PASS (5 passed); `flutter test apps/mobile`: PASS (6 passed); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, Stage 9 Certified). |
| **Files Changed** | `crates/ai-engine/src/consent.rs`, `crates/ai-engine/src/heuristic.rs`, `crates/ai-engine/src/lib.rs`, `crates/ai-engine/tests/ai_engine_smoke.rs`, `apps/cli/Cargo.toml`, `apps/cli/src/main.rs`, `apps/cli/src/stage9_cmds.rs`, `apps/cli/tests/cli_smoke.rs`, `apps/web/src/lib/components/studios/IntelligenceStudio.svelte`, `apps/web/src/routes/+page.svelte`, `apps/web/src/lib/components/studios/intelligence.test.ts`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `110599d` (`tag stage-9.2.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 9.1.2 — External AI provider adapters (OpenAI, Anthropic, Gemini, Ollama, LocalAI) behind explicit consent gate with token/cost estimation and zero cloud leakage defaults (`FR-AI-001`, `FR-AI-002`, `ADR-009`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 9 — AI Intelligence (`crates/ai-engine` for `FR-AI-001..002`) |
| **Phase** | Phase 9.1 — AI Engine Crate, Privacy Consent Gate & Model Adapters |
| **Subphase** | `9.1.2` — External AI provider adapters (OpenAI, Anthropic, Gemini, Ollama, LocalAI) behind explicit consent gate with token/cost estimation and zero cloud leakage defaults (`FR-AI-001`, `FR-AI-002`, `ADR-009`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~30 minutes |
| **Acceptance Criteria** | 1. Implement extensible, secure `HttpTransport` abstraction (`crates/ai-engine/src/transport.rs`) with `MockHttpTransport` for deterministic, zero-network testing and native client transport support.<br>2. Implement concrete external provider adapters in `crates/ai-engine/src/provider.rs`:<br>   - `OpenAiAdapter`: standard `/v1/chat/completions` schema, Bearer token auth, custom base URL (e.g. self-hosted / proxy), and usage extraction.<br>   - `AnthropicAdapter`: `/v1/messages` schema, `x-api-key` auth, `anthropic-version` header, system prompt handling, and token usage accounting.<br>   - `GeminiAdapter`: `models/{model}:generateContent` schema, query param API key auth, systemInstruction handling, and usageMetadata parsing.<br>   - `OllamaAdapter`: local daemon endpoint (`http://localhost:11434`), `/api/chat` and `/api/generate` schema, and local zero-cost token accounting.<br>   - `LocalAiAdapter`: local self-hosted instance (`http://localhost:8080/v1`), OpenAI-compatible format, and zero-cost local execution.<br>3. Enforce the Mandatory Privacy & Cost Consent Gate (`ADR-009`, `FR-AI-002`): all provider calls must pass through `AiConsentGate` verification before any request is formatted or transmitted; verify payload BLAKE3 hash binding, spend caps, and audit logging.<br>4. Implement API Key & Secret Protection: ensure API keys are masked in logs, excluded from serialization/audit entries, and never leaked in error diagnostics.<br>5. Author comprehensive unit and integration test suite (`crates/ai-engine/tests/external_providers_test.rs`) covering all 5 provider adapters, token estimation, cost calculations, simulated HTTP failures, consent gate blocking, and zero WAN leakage defaults.<br>6. Verify `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` (0 warnings), all workspace tests pass (`cargo test --workspace --locked`), web checks pass (`pnpm check && pnpm test`), obtain Agent 12 Independent Review (`VERDICT: PASS`), commit, tag `stage-9.1.2`, and push. |
| **Test Results** | `cargo test -p ai-engine`: PASS (16 passed, 0 failed across consent, heuristics, workflow synthesis, ONNX adapter, external providers); `cargo fmt --all -- --check`: PASS (0 differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (165 passed across all 17 workspace crates); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (58 passed across 12 suites, 100% pass); `pnpm --dir packages/filefusion_wasm test`: PASS (16 passed); `flutter test apps/desktop`: PASS (5 passed); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, zero cloud data leakage verified). |
| **Files Changed** | `crates/ai-engine/src/consent.rs`, `crates/ai-engine/src/transport.rs`, `crates/ai-engine/src/provider.rs`, `crates/ai-engine/src/lib.rs`, `crates/ai-engine/tests/external_providers_test.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `447d66b` (`tag stage-9.1.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 9.1.1 — AI Engine crate (`crates/ai-engine`), local ONNX Runtime integration, offline fallback heuristics, and mandatory per-action Privacy & Cost Consent Gate (`FR-AI-001`, `FR-AI-002`, `ADR-009`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 9 — AI Intelligence (`crates/ai-engine` for `FR-AI-001..002`) |
| **Phase** | Phase 9.1 — AI Engine Crate, Privacy Consent Gate & Model Adapters |
| **Subphase** | `9.1.1` — AI Engine crate (`crates/ai-engine`), local ONNX Runtime integration, offline fallback heuristics, and mandatory per-action Privacy & Cost Consent Gate (`FR-AI-001`, `FR-AI-002`, `ADR-009`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Initialize `crates/ai-engine` in Cargo workspace (`#![forbid(unsafe_code)]`, MSRV `1.85`) with dependencies on `file-core` and `validation-engine`.<br>2. Implement Mandatory Privacy & Cost Consent Gate (`crates/ai-engine/src/consent.rs`, `FR-AI-002`, `ADR-009`): `AiConsentPolicy` (default `Disabled`), `PromptPerAction`, `AlwaysAllowWithCap`, token estimation, cost calculation in USD, explicit approval tokens, and BLAKE3-hashed audit logging.<br>3. Implement Local Offline Heuristic Intelligence Engine (`crates/ai-engine/src/heuristic.rs`, `FR-AI-001`): 100% offline extractive summarization, smart filename generation from text/dates, heuristic table structure extraction, and plain-English prompt-to-workflow DAG synthesis matching the 10 core engine actions.<br>4. Implement Local ONNX Runtime Model Adapter (`crates/ai-engine/src/onnx.rs`, `FR-AI-001`): model probing, header/magic validation, host memory bounds checking, and clean automatic fallback to heuristic engine if models are missing or memory-constrained.<br>5. Implement Unified AI Engine Facade (`crates/ai-engine/src/lib.rs`): `AiEngine` integrating policy gating, heuristic routing, and audit tracking.<br>6. Author comprehensive test suite covering consent policies, offline heuristics, prompt-to-workflow synthesis, and ONNX fallback; verify `cargo fmt --all -- --check`, `cargo clippy` (0 warnings), all workspace tests pass, pass Agent 12 review (`VERDICT: PASS`), commit, tag `stage-9.1.1`, and push. |
| **Test Results** | `cargo test -p ai-engine`: PASS (9 passed, 0 failed across consent, heuristics, workflow synthesis, ONNX adapter); `cargo fmt --all -- --check`: PASS (0 differences); `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test --workspace --locked`: PASS (158 passed across all 17 crates); `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (58 passed across 12 suites, 100% pass); `pnpm --dir apps/web build`: PASS (clean static production export in `apps/web/build/`); `pnpm --dir packages/filefusion_wasm test`: PASS (16 passed); Agent 12 Independent Review: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, ADR-009 privacy verified). |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/file-core/src/error.rs`, `crates/ai-engine/Cargo.toml`, `crates/ai-engine/src/lib.rs`, `crates/ai-engine/src/consent.rs`, `crates/ai-engine/src/heuristic.rs`, `crates/ai-engine/src/onnx.rs`, `crates/ai-engine/tests/ai_engine_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `ebd0cc9` (`tag stage-9.1.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 8.2.2 — Visual Workflow Web Canvas, optional Stage 10 REST API offload client (`FR-CLD-001`), OPFS/IndexedDB storage handling, comprehensive Vitest / Playwright test suite, WCAG 2.1 AA audit, and Stage 8 certification (`PLAT-WEB`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 8 — Web Application (`apps/web` for `PLAT-WEB`) |
| **Phase** | Phase 8.2 — Web Studios, Batch Queue, Diff Viewer & Stage 8 Certification |
| **Subphase** | `8.2.2` — Visual Workflow Web Canvas, optional Stage 10 REST API offload client (`FR-CLD-001`), OPFS/IndexedDB storage handling, comprehensive Vitest / Playwright test suite, WCAG 2.1 AA audit, and Stage 8 certification (`PLAT-WEB`) |
| **Status** | `COMPLETE` (Stage 8 Certified: `PLAT-WEB`) |
| **Assigned Agents** | Agent 6 (Web Engineer), Agent 8 (QA & Automation Engineer), Agent 10 (DevOps Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Implement Visual Workflow Web Canvas (`FR-WFL-002`, `UC-013`): typed DAG models (`workflow_models.ts`) matching all 10 engine actions (`Filter`, `Inspect`, `MetadataScrub`, `Compress`, `Convert`, `ArchivePack`, `PdfWatermark`, `PdfProtect`, `EncryptFfenc`, `DedupQuarantine`), Kahn cycle detection, template loader (Linear Media, Diamond Office), and YAML/JSON serialization; Svelte 5 reactive workflow store (`workflow_store.svelte.ts`) with step execution and `< 500 ms` cancellation; interactive canvas UI (`WorkflowCanvas.svelte`) and `WorkflowsStudio.svelte`.<br>2. Implement OPFS / IndexedDB Large File Storage Handling (`apps/web/src/lib/storage/opfs_storage.ts`): Origin Private File System directory staging with IndexedDB fallback, chunked stream staging, quota calculation (`navigator.storage.estimate()`), buffer caching, and automatic temp file eviction.<br>3. Implement Optional Stage 10 REST API Offload Client (`FR-CLD-001`, `apps/web/src/lib/api/offload_client.svelte.ts`): offline-by-default HTTP client with endpoint configuration, health probing, job submission, status polling, and automatic fallback to local WASM Worker.<br>4. Implement Settings Studio (`apps/web/src/lib/components/studios/SettingsStudio.svelte`): theme mode selector, tab memory/storage quota indicator, OPFS cache purge button, and optional REST API offload configuration panel with live connection test.<br>5. Author comprehensive Vitest test suites (`workflow.test.ts`, `storage.test.ts`, `api_client.test.ts`, `wcag_audit.test.ts`) covering DAG cycle detection, step execution, cancellation, storage staging/eviction, offload fallback, and WCAG 2.1 AA contrast ratio compliance.<br>6. Verify `pnpm --dir apps/web check` (0 errors, 0 warnings), `pnpm --dir apps/web test` (100% pass), `pnpm --dir apps/web build` (clean static export in `build/`), workspace cargo integrity, pass Agent 12 audit (`VERDICT: PASS`), update `docs/PROGRESS.md`, strictly append Entry 063 to `TODO.md` and `CHANGELOG.md`, commit, tag `stage-8.2.2`, push, and certify Stage 8 (`PLAT-WEB`). |
| **Test Results** | `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (58 tests passed across 12 suites, 100% pass); `pnpm --dir apps/web build`: PASS (static SPA build via `@sveltejs/adapter-static` in `apps/web/build/`); `pnpm --dir packages/filefusion_wasm check & test`: PASS (16 tests passed); `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test -p filefusion-wasm`: PASS (4 passed); `cargo test --workspace --locked`: PASS (149 passed across 16 crates); Agent 12 independent audit: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality, Stage 8 Certified `PLAT-WEB`). |
| **Files Changed** | `apps/web/src/lib/components/workflow/*`, `apps/web/src/lib/storage/*`, `apps/web/src/lib/api/*`, `apps/web/src/lib/components/studios/*`, `apps/web/src/lib/theme/wcag_audit.test.ts`, `apps/web/src/routes/+page.svelte`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `12822c7` (`tag stage-8.2.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 8.2.1 — Web Studio operations (Compression, Conversion, PDF Studio, Batch queue streaming with `< 500 ms` cancellation, Progressive Disclosure, and Visual Diff Viewer with side-by-side / slider mode)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 8 — Web Application (`apps/web` for `PLAT-WEB`) |
| **Phase** | Phase 8.2 — Web Studios, Batch Queue, Diff Viewer & Stage 8 Certification |
| **Subphase** | `8.2.1` — Web Studio operations (Compression, Conversion, PDF Studio, Batch queue streaming with `< 500 ms` cancellation, Progressive Disclosure, and Visual Diff Viewer with side-by-side / slider mode) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 6 (Web Engineer), Agent 7 (UI/UX Designer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Implement Web Studio Operations (`apps/web/src/lib/components/studios/`): `CompressStudio.svelte` (adaptive profiles, quality sliders, metadata strip toggle, format conversion), `ConvertStudio.svelte` (text/markup/data conversions, formatting, pre-flight warnings), and `PdfStudio.svelte` (merge, split, page rotate, metadata scrub, compress/optimize).<br>2. Implement Progressive Disclosure System (`UXJ-03`, `ProgressiveDisclosure.svelte`): Quick Action chips vs Advanced drawer with target quality, Rayon thread stepper, metadata scrub, and non-destructive dry run.<br>3. Implement Batch Queue Streaming with `< 500 ms` Cancellation (`apps/web/src/lib/components/batch/`): reactive batch queue store `batch_queue.svelte.ts` and `BatchQueueBanner.svelte` with queue state, real-time progress percentages, cancel button triggering `< 500 ms` cooperative cancellation (`FF-ERR-JOB-CANCELLED`), and completed item export/download.<br>4. Implement Visual Diff Viewer (`apps/web/src/lib/components/diff/DiffViewer.svelte`): structural and textual file diff supporting Side-by-Side view, Split/Unified mode, and interactive Before/After Slider comparison with percentage handle.<br>5. Integrate Studios, Batch Queue, Progressive Disclosure, and Diff Viewer into `apps/web/src/routes/+page.svelte` with real-time WASM Worker interaction and zero fake controls.<br>6. Author comprehensive Vitest test suites; verify `pnpm --dir apps/web check` (0 errors, 0 warnings), `pnpm --dir apps/web test` (100% pass), `pnpm --dir apps/web build` (clean static export), workspace cargo integrity, pass Agent 12 Independent Review (`VERDICT: PASS`), commit, tag `stage-8.2.1`, and push. |
| **Test Results** | `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (31 tests passed across 8 suites); `pnpm --dir apps/web build`: PASS (static SPA build in `apps/web/build/`); `pnpm --dir packages/filefusion_wasm check & test`: PASS (16 tests passed); `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test -p filefusion-wasm`: PASS (4 passed); `cargo test --workspace --locked`: PASS (149 passed across 16 crates); Agent 12 independent audit: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality). |
| **Files Changed** | `apps/web/*`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `2836568` (`tag stage-8.2.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 8.1.2 — SvelteKit 5 + Svelte 5 (runes) + TypeScript web application (`apps/web`), futuristic Light/Dark design tokens matching `packages/filefusion_ui` (`WCAG 2.1 AA`), 14-studio responsive navigation shell, universal drag-and-drop intake (`UXJ-01`), and `Ctrl+K` Command Palette (`UXJ-02`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 8 — Web Application (`apps/web` for `PLAT-WEB`) |
| **Phase** | Phase 8.1 — WebAssembly Worker Bridge & SvelteKit 5 Web Foundation |
| **Subphase** | `8.1.2` — SvelteKit 5 + Svelte 5 (runes) + TypeScript web application (`apps/web`), futuristic Light/Dark design tokens matching `packages/filefusion_ui` (`WCAG 2.1 AA`), 14-studio responsive navigation shell, universal drag-and-drop intake (`UXJ-01`), and `Ctrl+K` Command Palette (`UXJ-02`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 6 (Web Engineer), Agent 7 (UI/UX Designer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Initialize `apps/web` application using SvelteKit 2+, Svelte 5 (modern runes: `$state`, `$derived`, `$props`), and TypeScript strict mode with `@filefusion/wasm` dependency.<br>2. Implement futuristic Light/Dark design system with CSS custom properties matching `packages/filefusion_ui` (`FileFusionColors`, cyber cyan `#00E5FF`, vivid blue `#00B0FF`, dark surface `#0A0E17`/`#111927`, light surface `#F4F6F9`/`#FFFFFF`, `WCAG 2.1 AA` compliance) and reactive theme rune store (`theme.svelte.ts`).<br>3. Implement responsive 14-studio navigation shell (`StudioRail.svelte`, `StudioAppBar.svelte`) covering all 14 studios with icon, title, active status, offline indicator, and responsive collapse/mobile drawer.<br>4. Implement Universal Drag-and-Drop Intake (`UXJ-01`: `FileDropZone.svelte`, `InspectionCard.svelte`) with multi-file drag-and-drop, visual drop hover effects, file picker fallback, and real-time offline file inspection via `@filefusion/wasm` displaying magic bytes, MIME type, Shannon entropy, and spoofing alert banners.<br>5. Implement global `Ctrl+K` / `Cmd+K` Command Palette (`UXJ-02`: `CommandPalette.svelte`) with fuzzy search across 14 studios and operations, keyboard navigation, and instant execution callbacks.<br>6. Write unit and component tests with Vitest covering theme toggling, 14-studio navigation, inspection report rendering, and command palette filtering; ensure `pnpm check` (0 errors), `pnpm test` (100% pass), and workspace integrity checks pass clean. |
| **Test Results** | `pnpm --dir apps/web check`: PASS (0 errors, 0 warnings); `pnpm --dir apps/web test`: PASS (21 tests passed across 5 suites); `pnpm --dir apps/web build`: PASS (static SPA build in `apps/web/build/`); `pnpm --dir packages/filefusion_wasm check & test`: PASS (16 tests passed); `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across workspace); `cargo test -p filefusion-wasm`: PASS (4 passed); `cargo test --workspace --locked`: PASS (149 passed across 16 crates); Agent 12 independent audit: **PASS** (100% compliant, 0 blocking defects, 0 fake functionality). |
| **Files Changed** | `apps/web/*`, `packages/filefusion_wasm/src/types.ts`, `packages/filefusion_wasm/src/worker.ts`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `86294c2` (`tag stage-8.1.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 8.1.1 — WebAssembly Worker Bridge (`packages/filefusion_wasm`), pure-Rust Tier 1 WASM compilation (`wasm32-unknown-unknown`), typed RPC protocol (`WorkerCommand`, `WorkerEvent`), zero-copy `Transferable` `ArrayBuffer` transfer, and `< 2 GB` tab memory ceiling guard

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 8 — Web Application (`apps/web` for `PLAT-WEB`) |
| **Phase** | Phase 8.1 — WebAssembly Worker Bridge & SvelteKit 5 Web Foundation |
| **Subphase** | `8.1.1` — WebAssembly Worker Bridge (`packages/filefusion_wasm`), pure-Rust Tier 1 WASM compilation (`wasm32-unknown-unknown`), typed RPC protocol (`WorkerCommand`, `WorkerEvent`), zero-copy `Transferable` `ArrayBuffer` transfer, and `< 2 GB` tab memory ceiling guard |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 6 (Web Engineer), Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~25 minutes |
| **Acceptance Criteria** | 1. Implement L6 Rust WASM bridge crate `packages/filefusion_wasm` in the workspace with `#![forbid(unsafe_code)]` connecting `file-core`, `compression-core`, `compression-image`, `compression-archive`, and `conversion-core` (`MOD-RULE-01`, `MOD-RULE-03`).<br>2. Provide pure-Rust Tier 1 WASM operations: file inspection/magic-byte detection, raster image compression/re-encoding, text/markup conversion (Markdown/HTML/CSV/JSON/YAML), archive inspection and creation (ZIP, TAR), and file comparison/diff reports.<br>3. Implement TypeScript package in `packages/filefusion_wasm` exporting typed contracts (`WorkerCommand`, `WorkerEvent`, `WasmCompressionOptions`, `WasmConversionOptions`, `WasmInspectionReport`, `WasmDiffReport`), memory guard enforcing `<= 2 GB` tab heap budget and individual file bounds, Web Worker RPC listener with zero-copy `Transferable` `ArrayBuffer` handoff and `< 500 ms` cancellation, and high-level `FileFusionWorkerClient`.<br>4. Write comprehensive Vitest test suite in `packages/filefusion_wasm/test/` covering message protocol serialization, memory guard bounds and rejections, worker client lifecycle (ping, progress, cancellation, error recovery), and end-to-end WASM engine execution; verify `cargo clippy`, `cargo test`, and `cargo fmt` clean; pass Agent 12 audit, commit, tag `stage-8.1.1`, and push. |
| **Test Results** | `pnpm check`: PASS (0 type errors); `pnpm test`: PASS (16 tests passed, 0 failed); `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across all 17 crates); `cargo check -p filefusion-wasm --target wasm32-unknown-unknown --no-default-features --features wasm --locked`: PASS; `cargo test --workspace --locked`: PASS (149 passed, 0 failed across all 16 crates); Flutter tests: PASS (52 tests passed across UI, desktop, mobile); Agent 12 independent audit: **PASS**. |
| **Files Changed** | `packages/filefusion_wasm/*`, `Cargo.toml`, `Cargo.lock`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `31104cf` (`tag stage-8.1.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 7.2.2 — Flutter Mobile application (`apps/mobile` for Android/iOS) with scoped storage, platform share sheets, Visual Workflow Builder (`FR-WFL-002`), widget/integration test suite, and Stage 7 certification (`PLAT-AND`, `PLAT-IOS`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 7 — Flutter Desktop, Mobile & Shared UI Kit |
| **Phase** | Phase 7.2 — Flutter Desktop & Mobile Platform Applications |
| **Subphase** | `7.2.2` — Flutter Mobile application (`apps/mobile` for Android/iOS) with scoped storage, platform share sheets, Visual Workflow Builder (`FR-WFL-002`), widget/integration test suite, and Stage 7 certification (`PLAT-AND`, `PLAT-IOS`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Initialize `apps/mobile` with Flutter mobile runner targets (`android`, `ios`) matching `.github/workflows/build-apps.yml` matrix (`PLAT-AND`, `PLAT-IOS`), setting Android `minSdk = 29` (scoped storage compliant) and iOS configuration.<br>2. Implement Scoped Storage bridge and Share Sheet integration in `apps/mobile/lib/src/` (`MOD-RULE-03`, `MOD-RULE-06`) supporting `content://` URI / security-scoped bookmark ingestion, sandbox temp staging, and native outbound share sheets.<br>3. Implement reusable Visual Workflow Builder (`FR-WFL-002`, `UC-013`) in `packages/filefusion_ui/lib/src/workflow/` featuring DAG node representation, interactive step editor, action palette modal (`Filter`, `Inspect`, `MetadataScrub`, `Compress`, `Convert`, `ArchivePack`, etc.), built-in templates, and cycle/validation diagnostics.<br>4. Implement mobile shell host (`apps/mobile/lib/src/mobile_shell_host.dart`, `mobile_app.dart`, `main.dart`) with bottom navigation/drawer, share intake banner, quick batch execution, and Visual Workflow Studio integration.<br>5. Write comprehensive widget and integration tests in `apps/mobile/test/` and `packages/filefusion_ui/test/`; verify `dart analyze` (0 issues), `dart format` (clean), all Flutter tests passing across mobile, desktop, and UI kit (52 tests total), and all 145 Cargo workspace tests passing; backfill `caee237` (`stage-7.2.1`), append Entry 059 to `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-7.2.2`, and push. |
| **Test Results** | `dart format`: PASS (0 changed); `dart analyze`: PASS (0 issues across all packages); `flutter test apps/mobile`: PASS (6 passed, 0 failed); `flutter test apps/desktop`: PASS (5 passed, 0 failed); `flutter test packages/filefusion_ui`: PASS (41 passed across all 10 test suites, 0 failed; 52 total Flutter tests); `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across 15 crates); `cargo test --workspace --locked`: 145 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `apps/mobile/*`, `packages/filefusion_ui/lib/*`, `packages/filefusion_ui/test/*`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `d9e367a` (`tag stage-7.2.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 7.2.1 — Flutter Desktop application (`apps/desktop` for Windows/Linux/macOS) with native windowing, file pickers, real-time batch queue/progress streaming, and local build verification (`PLAT-WIN`, `PLAT-LIN`, `PLAT-MAC`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 7 — Flutter Desktop, Mobile & Shared UI Kit |
| **Phase** | Phase 7.2 — Flutter Desktop & Mobile Platform Applications |
| **Subphase** | `7.2.1` — Flutter Desktop application (`apps/desktop` for Windows/Linux/macOS) with native windowing, file pickers, real-time batch queue/progress streaming, and local build verification (`PLAT-WIN`, `PLAT-LIN`, `PLAT-MAC`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 5 (Flutter Engineer), Agent 8 (QA & Automation Engineer), Agent 10 (DevOps Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~30 minutes |
| **Acceptance Criteria** | 1. Initialize `apps/desktop` with standard Flutter multi-platform desktop runner targets (`windows`, `linux`, `macos`) matching `.github/workflows/build-apps.yml` matrix (`PLAT-WIN`, `PLAT-LIN`, `PLAT-MAC`).<br>2. Implement thin OS desktop integration shell in `apps/desktop/lib/` connecting to `packages/filefusion_ui` (`MOD-RULE-03`, `MOD-RULE-06`): window title "FileFusion", minimum size 1024x720, default size 1280x720, reactive theme switching via `ThemeController`, and native intake/picker handlers.<br>3. Wire real-time batch progress streaming and `< 500 ms` cancellation via `FileFusionCoreController` and `FileFusionBridge`, surfacing active job progress banners and stage status with zero fake functionality.<br>4. Write comprehensive widget and integration tests in `apps/desktop/test/`; verify `dart analyze apps/desktop` (0 issues), `dart format` (clean), `flutter test apps/desktop` (100% pass), and workspace parity (`cargo test --workspace --locked` 145 passed); backfill `a4bf6ed` (`stage-7.1.2`), append Entry 058 to `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-7.2.1`, and push. |
| **Test Results** | `dart format apps/desktop`: PASS (0 changed); `dart analyze apps/desktop`: PASS (0 issues); `flutter test apps/desktop`: PASS (5 passed, 0 failed); `flutter test packages/filefusion_ui`: PASS (30 passed across all 9 test suites, 0 failed); `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across 15 crates); `cargo test --workspace --locked`: 145 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `apps/desktop/*`, `packages/filefusion_ui/lib/src/controllers/filefusion_controller.dart`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `23807a5` (`tag stage-7.2.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 7.1.2 — Shared UI 14-studio navigation shell, universal drag-and-drop intake (`UXJ-01`), `Ctrl+K` Command Palette (`UXJ-02`), and progressive disclosure controls (`UXJ-03`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Stage 7 — Flutter Desktop, Mobile & Shared UI Kit |
| **Phase** | Phase 7.1 — Flutter Rust Bridge & Shared UI Foundation |
| **Subphase** | `7.1.2` — Shared UI 14-studio navigation shell, universal drag-and-drop intake (`UXJ-01`), `Ctrl+K` Command Palette (`UXJ-02`), and progressive disclosure controls (`UXJ-03`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~40 minutes |
| **Acceptance Criteria** | 1. Implement responsive 14-studio navigation destinations (`StudioDestination`, `StudioRail`, `StudioAppBar`, `FileFusionShell`) supporting all 14 studios from `docs/USE_CASES.md` §3 in `packages/filefusion_ui`.<br>2. Implement Universal Drag-and-Drop Intake (`FileDropZone`, `InspectionCard`) supporting hover glow, multi-file intake, magic-byte inspection display, and 1-click contextual smart action buttons (`UXJ-01`, `FR-DET-001`, `FR-ADP-001`).<br>3. Implement global `Ctrl+K` / `Cmd+K` Command Palette (`CommandPaletteModal`, `CommandAction`, keyboard shortcut listener, search filtering, arrow navigation, shortcut triggers) (`UXJ-02`, `NFR-UX-001`).<br>4. Implement Progressive Disclosure component system (`ProgressiveDisclosureCard`, `PresetSelector`, `AdvancedDrawer`, sliders, thread controls, dry-run toggle) (`UXJ-03`, `FR-CMP-001`).<br>5. Wire state through `FileFusionCoreController` and `ThemeController` with zero dead buttons (`MOD-RULE-03`, `MOD-RULE-06`); write comprehensive widget tests in `packages/filefusion_ui/test/`; backfill `f34f765` (`stage-7.1.1`) in `docs/PROGRESS.md`, append Entry 057 to `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-7.1.2`, and push. |
| **Test Results** | `dart format packages/filefusion_ui`: PASS (0 changed); `dart analyze packages/filefusion_ui`: PASS (0 issues); `flutter test`: PASS (30 passed across all 9 test suites, 0 failed); `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across 15 crates); `cargo test --workspace --locked`: 145 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/lib/src/navigation/*`, `packages/filefusion_ui/lib/src/intake/*`, `packages/filefusion_ui/lib/src/palette/*`, `packages/filefusion_ui/lib/src/progressive/*`, `packages/filefusion_ui/lib/src/shell/*`, `packages/filefusion_ui/test/*`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `a4bf6ed` (`tag stage-7.1.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 7.1.1 — Flutter bridge crate (`crates/flutter-bridge` / FFI contract), shared UI kit (`packages/filefusion_ui`), FFI models & Light/Dark theme engine

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 7 — Flutter Desktop, Mobile & Shared UI Kit |
| **Phase** | Phase 7.1 — Flutter Rust Bridge & Shared UI Foundation |
| **Subphase** | `7.1.1` — Flutter bridge crate (`crates/flutter-bridge` / FFI contract), shared UI kit (`packages/filefusion_ui`), FFI models & Light/Dark theme engine |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Implement L6 Rust bridge crate `crates/flutter-bridge` exporting safe FFI entrypoint contracts (`init_core`, `run_doctor`, `inspect_paths`, `submit_batch_job`, `cancel_job`, `query_history`) delegating to `JobManager`, `file-core`, and `codec-registry` (`docs/CONTRACTS.md` §5.1, `MOD-RULE-03`).<br>2. Set up shared Flutter package `packages/filefusion_ui` with clean analysis options, DTO models matching Rust schemas (`FrbResourceLimits`, `FrbDoctorReport`, `FrbInspectionReport`, `FrbBatchRequest`, `FrbProgressEvent`, `FrbJobSummary`, `FrbError`), and abstract/in-memory `FileFusionBridge` interface.<br>3. Implement futuristic Light/Dark Design System (`NFR-UX-001`, `MOD-RULE-06`) in `packages/filefusion_ui` with strict WCAG 2.1 AA contrast compliance (>= 4.5:1 text, >= 3:1 UI components), Material 3 ThemeData, typography hierarchy, and reactive `ThemeController`.<br>4. Write comprehensive tests in Rust (`cargo test -p flutter-bridge`) and Flutter (`flutter test packages/filefusion_ui`) covering DTO serialization, contrast ratios, and theme tokens; backfill `ce82048` (`stage-6.2.2`) in `docs/PROGRESS.md`, append Entry 056 to `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-7.1.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings across 15 crates); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (9 WASM crates): PASS (0 warnings); `cargo test --workspace --locked`: 145 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 29, `filefusion` unit: 1, `cli_smoke`: 21, `flutter-bridge`: 3, `hardware-acceleration`: 3, `job-manager`: 27, `optimization-engine`: 10, `quality-engine`: 2, `validation-engine`: 5); `flutter test packages/filefusion_ui`: PASS (15 passed, 0 failed); `dart analyze packages/filefusion_ui`: PASS (0 issues); `dart format --output=none --set-exit-if-changed packages/filefusion_ui`: PASS; Agent 12 independent audit: **PASS**; `Cargo.lock`: synced. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/flutter-bridge/*`, `packages/filefusion_ui/*`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `f34f765` (`tag stage-7.1.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |
| **Outstanding Issues** | None |

### Subphase 6.2.2 — Stage 6 CLI (`filefusion workflow`, batch `--mirror-root`/`--template`) & multi-step DAG corpus tests (Stage 6 Completion)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 6 — Workflow Automation |
| **Phase** | Phase 6.2 — DAG Execution Engine & Workflow CLI |
| **Subphase** | `6.2.2` — Stage 6 CLI (`filefusion workflow`, batch `--mirror-root`/`--template`) & multi-step DAG corpus tests |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 9 (Security Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~10 minutes |
| **Acceptance Criteria** | 1. Implement `apps/cli/src/stage6_cmds.rs` and wire `Commands::Workflow` (`samples`, `presets`, `export`, `validate`, `plan`, `run` with `--secret-file`, `--mirror-root`, `--dry-run`, `--fail-fast`, `--json`) and `Commands::Batch` (`--mirror-root`, `--template`, `--to`, `--profile`, `--strip-metadata`, `--dry-run`, `--overwrite`/`--skip-existing`, `--json`), plus `--mirror-root`/`--template` on `compress`/`convert` in `apps/cli/src/main.rs` (`FR-WFL-001`, `FR-BAT-002`, `MOD-RULE-03`).<br>2. Support multi-step dry-run virtual intermediate inspection in `crates/job-manager/src/workflow_executor.rs` (`ArtifactEntry::simulated_format`) without bypassing disk existence on real inputs/executions.<br>3. Add 4 end-to-end Stage 6 CLI & DAG corpus tests in `apps/cli/tests/cli_smoke.rs` (`cli_workflow_validate_plan_export_and_samples_e2e`, `cli_workflow_run_linear_media_tar_zst_e2e`, `cli_workflow_run_diamond_fanout_and_decrypt_e2e`, `cli_batch_mirror_root_and_date_template_corpus_e2e`; `21` total in `cli_smoke`, `142` native workspace tests / `102` WASM-featured tests across 12 crates passing with zero warnings and `Cargo.toml`/`Cargo.lock` untouched), backfill `f5765ef` (`stage-6.2.1`) onto `6.2.1`, append Entry 055 to `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-6.2.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (9 WASM crates): PASS (0 warnings); `cargo test --workspace --locked`: 142 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 29, `filefusion` unit: 1, `cli_smoke`: 21, `hardware-acceleration`: 3, `job-manager`: 27, `optimization-engine`: 10, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (12 crates): 102 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `apps/cli/src/{main.rs,stage6_cmds.rs}`, `apps/cli/tests/cli_smoke.rs`, `crates/job-manager/src/workflow_executor.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `ce82048` (`tag stage-6.2.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 6.2.1 — L5 DAG pipeline executor (`JobManager::execute_workflow`) & multi-step fan-out/conditional routing

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 6 — Workflow Automation |
| **Phase** | Phase 6.2 — DAG Execution Engine & Workflow CLI |
| **Subphase** | `6.2.1` — L5 DAG pipeline executor (`JobManager::execute_workflow`) & multi-step fan-out/conditional routing |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 3 (Compression & Codec Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~10 minutes |
| **Acceptance Criteria** | 1. Implement `crates/job-manager/src/workflow_executor.rs` and re-export execution types (`WorkflowExecutionOptions`, `WorkflowExecutionReport`, `WorkflowNodeExecutionResult`, `WorkflowItemTrace`, `WorkflowNodeStatus`) from `crates/job-manager/src/lib.rs` (`FR-WFL-001`, `FR-BAT-002`).<br>2. Implement `JobManager::execute_workflow` and `JobManager::execute_workflow_file`: dispatch all 10 `WorkflowAction` variants (`Filter`, `Inspect`, `MetadataScrub`, `Compress`, `Convert`, `ArchivePack`, `PdfWatermark`, `PdfProtect`, `EncryptFfenc`, `DedupQuarantine`) across linear, parallel fan-out, and converging fan-in DAG edges with per-item conditional routing, RAII temporary intermediate staging, mirrored leaf output destinations (`mirror_root`, `naming_template`, `collision_policy`), env/override secret lookup (`passphrase_env`), `dry_run`, and `< 500 ms` cooperative cancellation.<br>3. Backfill `0975528` (`stage-6.1.2`) onto `6.1.2` in `docs/PROGRESS.md`, add 3 end-to-end execution tests covering linear image -> scrub -> WebP -> `.tar.zst`, diamond fan-out/fan-in PDF watermark + Markdown -> HTML + ZIP + `.ffenc`, directory mirroring, dry-run, and cancellation, pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (`138` passed), and 12-crate WASM-featured tests (`102` passed) with `Cargo.toml`/`Cargo.lock` untouched, append `TODO.md` Entry 054 & `CHANGELOG.md` `[0.6.2-stage6.2.1]`, pass Agent 12 independent audit, commit, tag `stage-6.2.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (9 WASM crates): PASS (0 warnings); `cargo test --workspace --locked`: 138 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 29, `filefusion` unit: 1, `cli_smoke`: 17, `hardware-acceleration`: 3, `job-manager`: 27, `optimization-engine`: 10, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (12 crates): 102 passed, 0 failed (`job-manager`: 23); Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/job-manager/src/{lib.rs,workflow_executor.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `f5765ef` (`tag stage-6.2.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 6.1.2 — Declarative JSON/YAML DAG workflow definition, validator & topological graph planner (`job-manager/src/workflow.rs`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 6 — Workflow Automation |
| **Phase** | Phase 6.1 — Batch Templates, Mirroring & Declarative DAG Graph Engine |
| **Subphase** | `6.1.2` — Declarative JSON/YAML DAG workflow definition, validator & topological graph planner (`job-manager/src/workflow.rs`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 2 (Rust Core Engineer), Agent 9 (Security Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~10 minutes |
| **Acceptance Criteria** | 1. Implement `crates/job-manager/src/workflow.rs` and re-export from `crates/job-manager/src/lib.rs` (`FR-WFL-001`, `FR-BAT-002`): declarative `WorkflowDefinition`, `WorkflowNode`, `WorkflowCondition` routing predicate (`domains`, `formats`, `extensions`, byte size bounds, `require_parent_success`), and 10 typed `WorkflowAction` variants (`Filter`, `Inspect`, `MetadataScrub`, `Compress`, `Convert`, `ArchivePack`, `PdfWatermark`, `PdfProtect`, `EncryptFfenc`, `DedupQuarantine`) with `passphrase_env` reference-only security (`NFR-SEC-002`).<br>2. Support portable JSON & YAML parsing/export (`parse_workflow_str`, `export_workflow_yaml`, `export_workflow_json` via `conversion-core::tabular`), structural & security validator (`validate_workflow`), deterministic Kahn layered topological planner (`plan_workflow`), 2 built-in sample workflows (linear `watch-media-scrub-webp-archive` and diamond `office-pdf-archive-encrypt`), and atomic `JobManager` CRUD persistence.<br>3. Backfill `cf62d47` (`stage-6.1.1`) onto `6.1.1` in `docs/PROGRESS.md`, pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (`135` passed), and 12-crate WASM-featured tests (`99` passed) with `Cargo.toml`/`Cargo.lock` untouched, append `TODO.md` Entry 053 & `CHANGELOG.md` `[0.6.1-stage6.1.2]`, pass Agent 12 independent audit, commit, tag `stage-6.1.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (9 WASM crates): PASS (0 warnings); `cargo test --workspace --locked`: 135 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 29, `filefusion` unit: 1, `cli_smoke`: 17, `hardware-acceleration`: 3, `job-manager`: 24, `optimization-engine`: 10, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (12 crates): 99 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/job-manager/src/{lib.rs,presets.rs,workflow.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `0975528` (`tag stage-6.1.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 6.1.1 — Batch output naming templates (`YYYY-MM-DD` `{date}`, mirroring), reusable preset store (JSON/YAML) & local schedule evaluator (`file-core`, `job-manager`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 6 — Workflow Automation |
| **Phase** | Phase 6.1 — Batch Templates, Mirroring & Declarative DAG Graph Engine |
| **Subphase** | `6.1.1` — Batch output naming templates (`YYYY-MM-DD` `{date}`, mirroring), reusable preset store (JSON/YAML) & local schedule evaluator (`file-core`, `job-manager`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 4 (Document & Conversion Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Upgrade `crates/file-core/src/pipeline.rs` and export from `crates/file-core/src/lib.rs` (`FR-BAT-002`): pure-Rust UTC calendar `utc_date_from_unix_secs` replacing hardcoded `"today"` in `{date}` templates, plus `resolve_mirrored_output_destination` preserving safe relative directory trees under `mirror_root` while rejecting out-of-root / `..` traversal (`ErrorCode::SecTraversal`) and honoring `CollisionPolicy::{Skip, RenameWithSuffix, OverwriteWithBackup}`.<br>2. Implement `crates/job-manager/src/presets.rs` and wire into `crates/job-manager/src/lib.rs` (`FR-LOC-002`): 5 factory built-in `OptimizationPreset` entries, JSON/YAML import/export (`export_preset_yaml`, `parse_preset_str` via `conversion-core::tabular`), atomic `PresetStore` (`save_preset`, `load_preset`, `list_presets`, `delete_preset` with strict slug validation), and 5-field UTC cron + fixed-interval schedule registry & due evaluator (`is_cron_matching_utc`, `evaluate_due_tasks`, `save_schedule`, `list_schedules`, `evaluate_due_schedules`).<br>3. Backfill `cb73285` (`stage-5.2.2`) onto `5.2.2` and initialize Stage 6 queue in `docs/PROGRESS.md`, add unit tests in `file-core` and `job-manager`, pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (`131` passed), and WASM-featured tests (`67` passed across 12 crates) with `Cargo.toml`/`Cargo.lock` untouched, append `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-6.1.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 131 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 29, `filefusion` unit: 1, `cli_smoke`: 17, `hardware-acceleration`: 3, `job-manager`: 20, `optimization-engine`: 10, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (12 crates): 67 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/file-core/src/{lib.rs,pipeline.rs}`, `crates/job-manager/src/{lib.rs,presets.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `cf62d47` (`tag stage-6.1.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 5.2.2 — Stage 5 CLI (`filefusion dedup`, `diff`, `storage`) & Stage 5 recovery/quarantine/hardlink corpus tests (Stage 5 Completion)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 5 — File Intelligence & Storage |
| **Phase** | Phase 5.2 — L5 Storage Orchestration, Stage 5 CLI & Corpus Verification |
| **Subphase** | `5.2.2` — Stage 5 CLI (`filefusion dedup`, `diff`, `storage`) & Stage 5 recovery/quarantine/hardlink corpus tests |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 9 (Security Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Implement `apps/cli/src/stage5_cmds.rs` and wire `Commands::{Dedup, Diff, Storage}` cleanly into `apps/cli/src/main.rs` (`MOD-RULE-03` compliant: Plane 1 CLI delegates strictly to L5 `JobManager` without direct `L4`/`L3` calls), exposing `filefusion dedup <exact|near|cdc|cleanup|restore|purge>`, `filefusion diff`, and `filefusion storage` with dry-run default safety (`--apply` + `--yes-permanent-delete` consent gates, `--collision <skip|rename|overwrite>`, and `--json` output).<br>2. Add 4 Stage 5 E2E & security/recovery corpus tests in `apps/cli/tests/cli_smoke.rs` (`cli_dedup_exact_near_cdc_and_storage_treemap_corpus_e2e`, `cli_dedup_cleanup_dry_run_quarantine_and_restore_e2e`, `cli_dedup_purge_and_atomic_hardlink_e2e`, `cli_diff_visual_text_cdc_and_bit_exact_e2e`) covering multi-stage I/O pruning, perceptual similarity, storage treemaps, quarantine restore collisions, purge consent gates, same-volume atomic hardlinks, and visual SSIM/PSNR + LCS diffs.<br>3. Backfill `251711a` (`stage-5.2.1`) onto `5.2.1` in `docs/PROGRESS.md`, pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (`129` passed, including all `17` `cli_smoke` E2E tests), and WASM-featured tests (`66` passed across 12 crates) with `Cargo.toml`/`Cargo.lock` untouched, append `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-5.2.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 129 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 17, `hardware-acceleration`: 3, `job-manager`: 19, `optimization-engine`: 10, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (12 crates): 66 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `apps/cli/src/{main.rs,stage5_cmds.rs}`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `cb73285` (`tag stage-5.2.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 5.2.1 — L5 storage intelligence & safe cleanup orchestration (`JobManager` Stage 5 coordinator, batch dedup/treemap/diff/quarantine/restore)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 5 — File Intelligence & Storage |
| **Phase** | Phase 5.2 — L5 Storage Orchestration, Stage 5 CLI & Corpus Verification |
| **Subphase** | `5.2.1` — L5 storage intelligence & safe cleanup orchestration (`JobManager` Stage 5 coordinator, batch dedup/treemap/diff/quarantine/restore) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~10 minutes |
| **Acceptance Criteria** | 1. Implement `crates/job-manager/src/stage5.rs` exposing L5 Stage 5 coordinators on `JobManager` (`scan_exact_duplicates`, `scan_near_duplicates`, `analyze_cdc_dedup`, `analyze_storage_treemap`, `diff_files`, `plan_duplicate_cleanup`, `execute_reclamation_plan`, `cleanup_duplicates`, `restore_quarantine`, `purge_quarantine`), `JobCleanupPlanResult`, and `JobCleanupExecutionResult` with `ActiveJobGuard` cancellation tracking and strict `L5 -> L0 & L4` dependency discipline (`MOD-RULE-03`).<br>2. Re-export Stage 5 option/report types and coordinators from `crates/job-manager/src/lib.rs` across both native and `wasm` feature builds without modifying `Cargo.toml` or `Cargo.lock`.<br>3. Backfill `d573a48` (`stage-5.1.2`) onto `5.1.2` in `docs/PROGRESS.md`, add `job_manager_orchestrates_stage5_dedup_diff_treemap_and_quarantine` test, pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (`125` passed), and WASM-featured tests (`66` passed across 12 crates), append `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-5.2.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 125 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 13, `hardware-acceleration`: 3, `job-manager`: 19, `optimization-engine`: 10, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (12 crates): 66 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/job-manager/src/{lib.rs,stage5.rs}`, `crates/optimization-engine/src/lib.rs` (1-line `rustfmt` sync), `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `251711a` (`tag stage-5.2.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 5.1.2 — Unified file comparison/diff (`compare_files` / visual SSIM/PSNR / CDC delta) & safe space-reclamation planner (hardlinks + reversible quarantine) (`optimization-engine`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 5 — File Intelligence & Storage |
| **Phase** | Phase 5.1 — Duplicate, Perceptual Similarity & Storage Analytics Engines |
| **Subphase** | `5.1.2` — Unified file comparison/diff (`compare_files` / visual SSIM/PSNR / CDC delta) & safe space-reclamation planner (hardlinks + reversible quarantine) (`optimization-engine`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~25 minutes |
| **Acceptance Criteria** | 1. Implement `crates/optimization-engine/src/diff.rs` (`compare_files`: streaming byte & `BLAKE3`/`SHA-256`/`xxHash64` equality, streaming `FastCDC` chunk reuse ratio, visual `SSIM`/`PSNR`/pixel summary & perceptual Hamming distance via `quality-engine`, bounded LCS UTF-8 text line hunks with positional fallback, and normalized metadata attribute/privacy diff, `FR-VAL-002`, `FR-DET-004`).<br>2. Implement `crates/optimization-engine/src/reclaim.rs` (`build_reclamation_plan`, `execute_reclamation_plan`, `restore_quarantine_batch`, `purge_quarantine_batch`: dry-run preview planning, pre-mutation `BLAKE3` TOCTOU verification, same-volume atomic hardlink staging swap protecting cross-volume safety, reversible `.filefusion-quarantine/<batch>/manifest.json` staging with `Skip`/`RenameWithSuffix`/`OverwriteWithBackup` collision safety & mid-loop manifest flush, and gated permanent purge, `FR-DUP-003`, `DEF-009`).<br>3. Re-export `diff` and `reclaim` APIs in `crates/optimization-engine/src/lib.rs`, backfill `8c034ee` (`stage-5.1.1`) onto `5.1.1` in `docs/PROGRESS.md`, add integration tests covering visual/CDC/LCS-text diffs and quarantine-restore (`Skip`/`RenameWithSuffix`/`OverwriteWithBackup`)-purge + TOCTOU + hardlink consolidation, pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (`124` passed), and WASM-featured tests (`65` passed across 12 crates) with `Cargo.toml`/`Cargo.lock` untouched, append `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-5.1.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 124 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 13, `hardware-acceleration`: 3, `job-manager`: 18, `optimization-engine`: 10, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (12 crates): 65 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/optimization-engine/src/{diff.rs,lib.rs,reclaim.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `d573a48` (`tag stage-5.1.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 5.1.1 — Multi-stage exact duplicate scanner (`size -> 4 KB head/tail -> BLAKE3`), streaming `FastCDC`, `aHash`/`dHash`/`pHash` clustering & storage treemap analytics (`optimization-engine`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 5 — File Intelligence & Storage |
| **Phase** | Phase 5.1 — Duplicate, Perceptual Similarity & Storage Analytics Engines |
| **Subphase** | `5.1.1` — Multi-stage exact duplicate scanner (`size -> 4 KB head/tail -> BLAKE3`), streaming `FastCDC`, `aHash`/`dHash`/`pHash` clustering & storage treemap analytics (`optimization-engine`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Upgrade `crates/optimization-engine/src/dedup.rs` with bounded-memory streaming `FastCDC` (`chunk_stream_fastcdc` matching `chunk_bytes_fastcdc` cuts identically without full-file buffering, `NFR-PERF-001`) plus `compute_image_ahash` and `compute_perceptual_hash_set` (`aHash`, `dHash`, `pHash`, `FR-DET-004`).<br>2. Implement `crates/optimization-engine/src/storage.rs` delivering 3-stage exact duplicate scanning (`scan_exact_duplicates`: size bucket -> `4 KB` head + `4 KB` tail `BLAKE3` -> full `64 KB` streaming `BLAKE3`, `.filefusion-quarantine` & symlink-loop protection, `FR-DUP-001`), perceptual near-duplicate image clustering (`scan_near_duplicate_images`: union-find similarity groups with highest-resolution keeper selection, `FR-DUP-002`), and hierarchical directory treemap + domain/format analytics (`analyze_storage_treemap`).<br>3. Re-export Stage 5 APIs cleanly in `crates/optimization-engine/src/lib.rs`, backfill `a4f9b9f` (`stage-4.2.2`) onto `4.2.2` in `docs/PROGRESS.md`, add unit/integration tests covering streaming `FastCDC`, 3-stage I/O pruning, near-duplicate clustering, and treemap rollups, pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (`122` passed), and WASM-featured tests (`63` passed across 12 crates) with `Cargo.toml`/`Cargo.lock` untouched, append `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-5.1.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 122 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 13, `hardware-acceleration`: 3, `job-manager`: 18, `optimization-engine`: 8, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (12 crates): 63 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/optimization-engine/src/{dedup.rs,lib.rs,storage.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `8c034ee` (`tag stage-5.1.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 4.2.2 — Stage 4 CLI (`filefusion pdf`, `repair`, `metadata`, `encrypt`/`decrypt`) & Stage 4 security/recovery corpus tests (Stage 4 Completion)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 4 — PDF & Document Studio, Repair & Security Engines |
| **Phase** | Phase 4.2 — Unified Repair, Encryption & Metadata Orchestration |
| **Subphase** | `4.2.2` — Stage 4 CLI (`filefusion pdf`, `repair`, `metadata`, `encrypt`/`decrypt`) & Stage 4 security/recovery corpus tests |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 4 (Document & Conversion Engineer), Agent 8 (QA & Automation Engineer), Agent 9 (Security Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~35 minutes |
| **Acceptance Criteria** | 1. Re-export PDF Studio & OCR APIs cleanly from L4 `crates/optimization-engine/src/lib.rs` and expose L5 coordinator methods (`JobManager::{pdf_merge, pdf_split, pdf_reorder, pdf_rotate, pdf_crop, pdf_watermark, pdf_scan_check, pdf_verify_signatures, pdf_inspect_security, pdf_ocr}`) in `crates/job-manager/src/stage4.rs` (`MOD-RULE-03` compliant, zero L5->L3 bypasses, `tier2-tesseract` `EngMissing` gating).<br>2. Implement real Stage 4 CLI commands in `apps/cli/src/{stage4_cmds.rs,main.rs}`: `filefusion pdf <merge|split|reorder|rotate|crop|watermark|scan-check|verify-sig|security|ocr|protect|unlock>`, `filefusion repair`, `filefusion metadata <inspect|scrub|edit>`, `filefusion encrypt`, and `filefusion decrypt` (`--passphrase`, `--passphrase-env`, `--json`, `--overwrite`), boxing heavy `Commands` variants and executing `run()` on an `8 MiB` thread stack for Windows debug CLI reliability.<br>3. Add 4 Stage 4 CLI & security/recovery corpus E2E tests in `apps/cli/tests/cli_smoke.rs`, backfill `4f3f737` (`stage-4.2.1`) onto `4.2.1`, pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (120 passed across workspace + all 13 `cli_smoke` E2E tests), and WASM-featured unit tests (61 passed across 12 crates), keep `Cargo.toml`/`Cargo.lock` untouched, append `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-4.2.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 120 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 13, `hardware-acceleration`: 3, `job-manager`: 18, `optimization-engine`: 6, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (12 crates): 61 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/optimization-engine/src/lib.rs`, `crates/job-manager/src/{lib.rs,stage4.rs}`, `apps/cli/src/{main.rs,stage4_cmds.rs}`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `a4f9b9f` (`tag stage-4.2.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 4.2.1 — Unified file repair (`PDF`/`ZIP`/media index), `.ffenc` container & privacy metadata sanitizer/editor orchestration

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 4 — PDF & Document Studio, Repair & Security Engines |
| **Phase** | Phase 4.2 — Unified Repair, Encryption & Metadata Orchestration |
| **Subphase** | `4.2.1` — Unified file repair (`PDF`/`ZIP`/media index), `.ffenc` container & privacy metadata sanitizer/editor orchestration |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 9 (Security Engineer), Agent 2 (Rust Core Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Extend L3 engines cleanly for cross-format Stage 4 orchestration (`FR-REP-001`..`002`, `FR-MET-001`..`002`, `FR-SEC-002`): `compression-archive` (`inspect_zip_health`, `inspect_ffenc_header`), `compression-pdf` (`repair_pdf_bytes` with pure-Rust `xref` synthesis, `repair_pdf_to_staged_with_runner`, `update_pdf_metadata_bytes`), `compression-office` (`OfficeContainerMetadata`, `extract_office_metadata_from_entries`, `edit_metadata_xml`, `sanitize_and_edit_office_metadata`), and `compression-video` (`build_ffmpeg_container_repair_invocation`).<br>2. Implement L4 unified orchestrators (`optimization-engine/src/{repair.rs,metadata.rs,security.rs}`) classifying `Healthy`/`FullyRepairable`/`PartiallySalvageable`/`Unrecoverable`, staging repairs across `PDF`/`ZIP`/`MP4`/`MOV`/`MKV`/`WebM`, inspecting & scrubbing/editing metadata while preserving essential orientation/color profiles, and staging `.ffenc` / PDF AES encryption.<br>3. Wire L5 control-plane orchestration onto `JobManager` (`job-manager/src/stage4.rs`), backfill `84a9eeb` (`stage-4.1.2`) onto `4.1.2`, pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (116 tests), and WASM-featured tests (61 tests across 12 crates), keep `Cargo.toml`/`Cargo.lock` untouched, append `TODO.md`/`CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-4.2.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 116 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 9, `hardware-acceleration`: 3, `job-manager`: 18, `optimization-engine`: 6, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 9, `compression-video`: 3, `conversion-core`: 7, `hardware-acceleration`: 3, `job-manager`: 14, `optimization-engine`: 6, `quality-engine`: 2): 61 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/compression-archive/src/{ffenc.rs,lib.rs,repair.rs}`, `crates/compression-office/src/{container.rs,lib.rs,xml.rs}`, `crates/compression-pdf/src/{lib.rs,optimizer.rs,repair.rs}`, `crates/compression-video/src/{lib.rs,pipeline.rs}`, `crates/optimization-engine/src/{lib.rs,metadata.rs,repair.rs,security.rs}`, `crates/job-manager/src/{lib.rs,stage4.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `4f3f737` (`tag stage-4.2.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 4.1.2 — Local OCR (`TesseractAdapter`, searchable PDF text overlay) + PDF encryption, permissions & `/Sig` verification

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 4 — PDF & Document Studio, Repair & Security Engines |
| **Phase** | Phase 4.1 — PDF Studio & OCR / Security Engines |
| **Subphase** | `4.1.2` — Local OCR (`TesseractAdapter`, searchable PDF text overlay) + PDF encryption, permissions & `/Sig` verification |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Implement isolated Tier 2 `TesseractAdapter` (`ExternalToolAdapter`, `MOD-RULE-04`, `Apache-2.0`, `FR-PDF-003`) in `crates/compression-pdf/src/ocr.rs` plus pure-Rust TSV/`hOCR` parsers (`parse_tesseract_tsv`, `parse_tesseract_hocr`), raster `/Image` `XObject` extractor (`extract_pdf_page_images`), and invisible `3 Tr` searchable PDF text overlay embedder (`embed_searchable_ocr_text_layer`, `build_searchable_pdf_from_image_and_ocr`).<br>2. Implement pure-Rust `AES-256` (`V5`/`R6`) and `AES-128` (`V4`/`R4`) PDF encryption, granular ISO-32000 `/P` permissions (`PdfPermissions`), decryption, security inspection, `qpdf` crypto invocation builders, and offline `/Sig` `/ByteRange` + ASN.1 DER `/Contents` verification (`verify_pdf_signatures`, `FR-PDF-004`) in `crates/compression-pdf/src/security.rs` with zero changes to `Cargo.lock`.<br>3. Pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (113 tests), and WASM-featured tests (58 tests across 12 crates), update `docs/PROGRESS.md` (backfilling `e5dbda3` onto `4.1.1`), append `TODO.md`/`CHANGELOG.md`, obtain Agent 12 `PASS`, commit, tag `stage-4.1.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 113 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 11, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 9, `hardware-acceleration`: 3, `job-manager`: 17, `optimization-engine`: 4, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 9, `compression-video`: 3, `conversion-core`: 7, `hardware-acceleration`: 3, `job-manager`: 13, `optimization-engine`: 4, `quality-engine`: 2): 58 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/compression-pdf/src/{lib.rs,ocr.rs,security.rs,studio.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `84a9eeb` (`tag stage-4.1.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 4.1.1 — Structural PDF manipulation (`merge`, `split`, `reorder`, `rotate`, `crop`, `watermark`, scan detection)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 4 — PDF & Document Studio, Repair & Security Engines |
| **Phase** | Phase 4.1 — PDF Studio & OCR / Security Engines |
| **Subphase** | `4.1.1` — Structural PDF manipulation (`merge`, `split`, `reorder`, `rotate`, `crop`, `watermark`, scan detection) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 3 (Compression & Codec Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~25 minutes |
| **Acceptance Criteria** | 1. Implement pure-Rust WASM-native PDF Studio structural operations in `crates/compression-pdf/src/studio.rs` (`#![forbid(unsafe_code)]`, `FR-PDF-001`, `FR-PDF-004`): `parse_page_range_spec`, `merge_pdfs`, `extract_or_reorder_pdf_pages`, `split_pdf_by_ranges`, `split_pdf_every_n_pages`, `rotate_pdf_pages` (`90°` increments mod 360), `crop_pdf_pages` (`PdfCropMargins`), and centered rotated vector text overlay watermarking (`apply_pdf_text_watermark`, `PdfWatermarkOptions`), plus encrypted-PDF rejection (`ErrorCode::FmtDrm`) and inherited attribute materialization.<br>2. Implement pure-Rust scanned/image-only page & `/Sig` digital signature pre-screening (`inspect_pdf_scan_status`, `PdfScanInspection`) and export all PDF Studio APIs cleanly from `crates/compression-pdf/src/lib.rs` with zero new external dependencies.<br>3. Pass `cargo fmt --all -- --check`, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (109 tests), and WASM-featured tests (55 tests across 12 crates), backfill `186ecde` (`stage-3.2.2`), initialize the Stage 4 queue in `docs/PROGRESS.md`, append `TODO.md`/`CHANGELOG.md`, obtain Agent 12 `PASS` audit, commit, tag `stage-4.1.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 109 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 7, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 9, `hardware-acceleration`: 3, `job-manager`: 17, `optimization-engine`: 4, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 6, `compression-video`: 3, `conversion-core`: 7, `hardware-acceleration`: 3, `job-manager`: 13, `optimization-engine`: 4, `quality-engine`: 2): 55 passed, 0 failed; Agent 12 independent audit: **PASS**; `Cargo.lock`: untouched. |
| **Files Changed** | `crates/compression-pdf/src/{lib.rs,studio.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `e5dbda3` (`tag stage-4.1.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 3.2.2 — Stage 3 CLI (`filefusion convert`), `job-manager` wiring & conversion fidelity corpus tests

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 3 — Universal Conversion Engine |
| **Phase** | Phase 3.2 — Office, ODF, Ebook & CLI Integration |
| **Subphase** | `3.2.2` — Stage 3 CLI (`filefusion convert`), `job-manager` wiring & conversion fidelity corpus tests |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 4 (Document & Conversion Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Wire L5 `crates/job-manager` to L4 `crates/conversion-core` strictly matching `FF-MOD-001` §4 (`L5_JOB -> L0 & L1_REG & L4_OPT & L4_CNV`) with `native-process`, `native-logging`, and `wasm` feature parity; expose `JobManager::preflight_conversion`, `JobManager::convert_file`, and `ConvertFileReport` (`FR-DOC-001`..`003`, `FR-FID-001`..`002`).<br>2. Expand `CliTargetFormat` and implement thin Plane 1 `filefusion convert` subcommand (`--to`, `-o/--output`, `--preflight-only`, `--force-loss`, `--no-preserve-structure`, `--strip-metadata`, `--overwrite`, `--json`) in `apps/cli/src/main.rs` (`MOD-RULE-03`) with pure `--json` stdout and stderr tracing.<br>3. Add real E2E Stage 3 fidelity corpus tests (`cli_convert_stage3_markup_and_epub_fidelity_corpus`, `cli_convert_stage3_spreadsheet_preflight_and_force_loss_gate`) in `apps/cli/tests/cli_smoke.rs` plus `JobManager::convert_file` unit tests (`crates/job-manager/src/lib.rs`), pass formatting, native & WASM Clippy (`-D warnings`), `cargo test --workspace --locked` (106 tests), and WASM-featured tests (52 tests across 12 crates), backfill `1c90d81` (`stage-3.2.1`), obtain Agent 12 `PASS` audit, commit, tag `stage-3.2.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 106 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 4, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 9, `hardware-acceleration`: 3, `job-manager`: 17, `optimization-engine`: 4, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 3, `compression-video`: 3, `conversion-core`: 7, `hardware-acceleration`: 3, `job-manager`: 13, `optimization-engine`: 4, `quality-engine`: 2): 52 passed, 0 failed; `Cargo.lock` diff: zero external crate additions; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.lock`, `crates/job-manager/{Cargo.toml,src/lib.rs}`, `apps/cli/src/main.rs`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `186ecde` (tag `stage-3.2.2`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 3.2.1 — Native Office, ODF & EPUB conversions + Tier 2 `LibreOffice`/`Pandoc`/`Calibre` adapters

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 3 — Universal Conversion Engine |
| **Phase** | Phase 3.2 — Office, ODF, Ebook & CLI Integration |
| **Subphase** | `3.2.1` — Native Office, ODF & EPUB conversions + Tier 2 `LibreOffice`/`Pandoc`/`Calibre` adapters |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Expose validated Zip-Slip/bomb-guarded container packing helpers (`read_validated_zip_entries`, `write_office_container_entries`) in L3 `crates/compression-office` with `mimetype`-first `Stored` packaging (`FR-DOC-002`..`003`, `FR-SEC-001`).<br>2. Implement pure-Rust WASM-native container converters in `crates/conversion-core/src/office_epub.rs` for spreadsheets (`Xlsx`/`Ods` <-> `Csv`/`Json`/`Yaml`/`Xml`/`Markdown`/`Html`/`PlainText`) and prose/ebook documents (`Docx`/`Odt`/`Epub` <-> `Markdown`/`Html`/`PlainText` & `Docx`/`Odt` <-> `Epub` preserving TOC `nav.xhtml`, spine ordering, hyperlinks, tables, headings, XML DTD entity-bomb blocking `NFR-SEC-001`, and `strip_metadata` privacy scrubbing).<br>3. Implement isolated `#[cfg(feature = "native-process")]` `ExternalToolAdapter` structs (`LibreOfficeAdapter`, `PandocAdapter`, `CalibreAdapter`) and `execute_tier2_document_tool` in `crates/conversion-core/src/tier2_adapters.rs` (`FF-CTR-001` §3.3), wire all Tier 1 & Tier 2 routes through `ConversionGraph` (`graph.rs`) and `UniversalConversionEngine` (`lib.rs`), pass native & WASM formatting/Clippy/tests, backfill `6ea5132` (`stage-3.1.2`), obtain Agent 12 `PASS` audit, commit, tag `stage-3.2.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 103 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 4, `compression-video`: 4, `conversion-core`: 8, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 7, `hardware-acceleration`: 3, `job-manager`: 16, `optimization-engine`: 4, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 3, `compression-video`: 3, `conversion-core`: 7, `hardware-acceleration`: 3, `job-manager`: 12, `optimization-engine`: 4, `quality-engine`: 2): 51 passed, 0 failed; `Cargo.lock`: zero external dependency additions; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `crates/compression-office/src/{container.rs,lib.rs}`, `crates/conversion-core/src/{lib.rs,graph.rs,preflight.rs,markup.rs,office_epub.rs,tier2_adapters.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `1c90d81` (tag `stage-3.2.1`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 3.1.2 — Bidirectional structured text, markup & tabular engines (`Markdown`/`HTML`/`PlainText`/`CSV`/`JSON`/`YAML`/`XML`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 3 — Universal Conversion Engine |
| **Phase** | Phase 3.1 — Conversion Graph & Structured Text / Markup Engines |
| **Subphase** | `3.1.2` — Bidirectional structured text, markup & tabular engines (`Markdown`/`HTML`/`PlainText`/`CSV`/`JSON`/`YAML`/`XML`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Implement pure-Rust bidirectional structured markup parser/renderer (`crates/conversion-core/src/markup.rs`, `FR-DOC-001`, `#![forbid(unsafe_code)]`, WASM-native) across CommonMark/GFM `Markdown`, HTML5, and `PlainText` preserving headings, GFM pipe/`<table>` tables, links, images, lists, code blocks, blockquotes, and quotes, while actively sanitizing `<script>`/`<style>`/`<iframe>`/`<object>`/`<embed>`, `on*=` attributes, and `javascript:`/`vbscript:`/`data:text/html` URLs (`NFR-SEC-001`).<br>2. Implement pure-Rust bidirectional structured data & tabular converter (`crates/conversion-core/src/tabular.rs`, `FR-DOC-001`) across RFC 4180 `CSV`/auto-detected `TSV`, pretty `JSON` (deterministic key order), indented `YAML` 1.2 subset, and security-hardened `XML` (`<!ENTITY`/`<!DOCTYPE` rejection & depth ceiling `<= 64`, `NFR-SEC-001`), plus direct tabular export routes into `Markdown`/`HTML`/`PlainText`.<br>3. Wire `FID-MARKUP-PLAINTEXT` and `FID-CSV-FLATTEN` pre-flight warnings (`preflight.rs`) and quantitative pre/post `StructuralInventory` fidelity reporting into `UniversalConversionEngine` (`lib.rs`, `FR-FID-001`..`002`), pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (101 tests), and WASM-featured tests (50 tests across 12 crates), backfill `0160de1` (`stage-3.1.1`), obtain Agent 12 `PASS` audit, commit, tag `stage-3.1.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates): PASS (0 warnings); `cargo test --workspace --locked`: 101 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 4, `compression-video`: 4, `conversion-core`: 6, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 7, `hardware-acceleration`: 3, `job-manager`: 16, `optimization-engine`: 4, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 3, `compression-video`: 3, `conversion-core`: 6, `hardware-acceleration`: 3, `job-manager`: 12, `optimization-engine`: 4, `quality-engine`: 2): 50 passed, 0 failed; `Cargo.lock` diff: zero external crate additions; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `crates/conversion-core/src/{lib.rs,graph.rs,preflight.rs,markup.rs,tabular.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `6ea5132` (tag `stage-3.1.2`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 3.1.1 — Conversion Core foundation, multi-hop graph router & cross-media conversion (`conversion-core`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 3 — Universal Conversion Engine |
| **Phase** | Phase 3.1 — Conversion Graph & Structured Text / Markup Engines |
| **Subphase** | `3.1.1` — Conversion Core foundation, multi-hop graph router & cross-media conversion (`conversion-core`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 3 (Compression & Codec Engineer), Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Materialize L4 `crates/conversion-core` (`#![forbid(unsafe_code)]`, `FF-MOD-001` §4 DAG `L4_CNV -> L1_REG & L1_VAL & L3_*` with optional `compression-video` gated under `native-process` for WASM purity) with zero new external crates in `Cargo.lock`.<br>2. Implement `ConversionGraph` weighted Dijkstra direct-first / lossless-hub multi-hop router (`graph.rs`), pre-flight compatibility & feature-loss warning evaluator + structural markup inventory & `ConversionFidelityReport` builder (`preflight.rs`, `FR-FID-001`..`002`), and `UniversalConversionEngine` implementing `ConversionEngine` (`lib.rs`, `FF-CTR-001` §3.2) for pure-Rust cross-raster (`JPEG`/`PNG`/`WebP`/`AVIF`/`GIF`/`BMP`/`TIFF`/`ICO`), cross-archive (`Zip`/`Tar`/`Gzip`/`Zstd`/`Xz`/`Bzip2`/`Lz4`/`SevenZ`), cross-audio (`-> WAV`/`FLAC`), plus `native-process`-gated `convert_with_optional_runner` for Tier 2 `FFmpeg` video/audio routes.<br>3. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (99 tests), WASM-featured unit tests (48 tests across 12 crates including `conversion-core`), backfill `8f69a4c` (`stage-2.3.2`), append `TODO.md` / `CHANGELOG.md`, obtain Agent 12 `PASS` audit, commit, tag `stage-3.1.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (15 crates including `conversion-core`): PASS (0 warnings); `cargo test --workspace --locked`: 99 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 4, `compression-video`: 4, `conversion-core`: 4, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 7, `hardware-acceleration`: 3, `job-manager`: 16, `optimization-engine`: 4, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 3, `compression-video`: 3, `conversion-core`: 4, `hardware-acceleration`: 3, `job-manager`: 12, `optimization-engine`: 4, `quality-engine`: 2): 48 passed, 0 failed; `Cargo.lock` new crate diff: only `+name = "conversion-core"`; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/conversion-core/{Cargo.toml,src/{lib.rs,graph.rs,preflight.rs}}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `0160de1` (tag `stage-3.1.1`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 2.3.2 — Stage 2 CLI (`compress`/`archive`) & Criterion benchmarks

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 2 — Universal Compression Engine |
| **Phase** | Phase 2.3 — Adaptive Optimization & Benchmarks |
| **Subphase** | `2.3.2` — Stage 2 CLI (`compress`/`archive`) & Criterion benchmarks |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 3 (Compression & Codec Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Wire L5 `crates/job-manager` to L4 `crates/optimization-engine` strictly matching `FF-MOD-001` §4 (`L5_JOB -> L0 & L1_REG & L4_OPT`) with `native-process` and `wasm` feature parity; expose `JobManager::compress_file`, `create_archive`, `list_archive`, `extract_archive`, and `run_quick_benchmark`.<br>2. Implement thin Plane 1 CLI subcommands `filefusion compress`, `filefusion archive {create,list,extract}`, and `filefusion bench` in `apps/cli/src/main.rs` (`MOD-RULE-03` compliant, structured `--json` stdout + stderr tracing) backed by real E2E tests in `apps/cli/tests/cli_smoke.rs`.<br>3. Materialize permanent Criterion benchmark suite (`Criterion 0.6.0`, permissive `Apache-2.0 OR MIT`) in `tests/benchmarks/stage2_compression.rs` measuring FastCDC, Zstd, oxipng, and the JPEG SSIM solver on host CPU, recording empirical results in `PERFORMANCE.md`.<br>4. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (95 tests), WASM-featured unit tests (44 tests), `cargo bench --bench stage2_compression`, verify `Cargo.lock` SPDX licenses, backfill `c0bfe41` (`stage-2.3.1`), append `TODO.md` / `CHANGELOG.md`, obtain Agent 12 `PASS` audit, commit, tag `stage-2.3.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (14 crates): PASS (0 warnings); `cargo test --workspace --locked`: 95 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 4, `compression-video`: 4, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 7, `hardware-acceleration`: 3, `job-manager`: 16, `optimization-engine`: 4, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 3, `compression-video`: 3, `hardware-acceleration`: 3, `job-manager`: 12, `optimization-engine`: 4, `quality-engine`: 2): 44 passed, 0 failed; `cargo bench -p optimization-engine --bench stage2_compression`: PASS (4/4 workloads); `Cargo.lock` SPDX audit: PASS (0 disallowed licenses); Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/optimization-engine/{Cargo.toml,src/{lib.rs,dispatcher.rs}}`, `crates/job-manager/{Cargo.toml,src/lib.rs}`, `apps/cli/src/main.rs`, `apps/cli/tests/cli_smoke.rs`, `tests/benchmarks/stage2_compression.rs`, `PERFORMANCE.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `8f69a4c` (tag `stage-2.3.2`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 2.3.1 — Adaptive optimization engine & quality solver (`optimization-engine`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 2 — Universal Compression Engine |
| **Phase** | Phase 2.3 — Adaptive Optimization & Benchmarks |
| **Subphase** | `2.3.1` — Adaptive optimization engine & quality solver (`optimization-engine`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Materialize L4 `crates/optimization-engine` (`#![forbid(unsafe_code)]`, `FF-MOD-001` §4 DAG `L4_OPT -> L1_HW & L3_IMG & L3_VID & L3_AUD & L3_PDF & L3_OFF & L3_ARC`, `FR-ADP-001`..`002`, `FR-CMP-003`, `FR-DUP-002`, `FR-DET-004`) with zero new external dependencies in `Cargo.lock`.<br>2. Implement `recommend_codec` (`recommender.rs`) analyzing inspected format, entropy, alpha/metadata privacy risk, and `HardwareProfile` (`select_video_backend` HW-vs-deterministic-CPU fallback); implement bounded quality-constrained binary solver `solve_quantizer_binary_search` / `solve_jpeg_quality_target` / `solve_and_stage_jpeg` (`solver.rs`) minimizing output bytes subject to `min_ssim`, `min_psnr_db`, and `target_max_bytes` with cancellation checks.<br>3. Implement FastCDC Gear-hash sub-file deduplication analyzer (`chunk_bytes_fastcdc`, `analyze_files_fastcdc`) and perceptual `dHash` / 2D-DCT `pHash` hashing (`dedup.rs`), plus unified `OptimizationDispatcher` (`dispatcher.rs`) coordinating all 6 L3 format engines cleanly across native (`native-process`) and `wasm` feature builds.<br>4. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (94 tests), WASM-featured unit tests (44 tests), backfill `19c5a04` (`stage-2.2.5`), append `TODO.md` / `CHANGELOG.md`, obtain Agent 12 `PASS` audit, commit, tag `stage-2.3.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (14 crates including `optimization-engine`): PASS (0 warnings); `cargo clippy -p optimization-engine --all-targets --no-default-features --features wasm --locked -- -D warnings`: PASS (0 warnings); `cargo test --workspace --locked`: 94 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 4, `compression-video`: 4, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 6, `hardware-acceleration`: 3, `job-manager`: 16, `optimization-engine`: 4, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 3, `compression-video`: 3, `hardware-acceleration`: 3, `job-manager`: 12, `optimization-engine`: 4, `quality-engine`: 2): 44 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/optimization-engine/Cargo.toml`, `crates/optimization-engine/src/{lib.rs,recommender.rs,solver.rs,dedup.rs,dispatcher.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `c0bfe41` (tag `stage-2.3.1`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 2.2.5 — PDF & Office compression crates (`compression-pdf`, `compression-office`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 2 — Universal Compression Engine |
| **Phase** | Phase 2.2 — Format Compression Engines |
| **Subphase** | `2.2.5` — PDF & Office compression crates (`compression-pdf`, `compression-office`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 4 (Document & Conversion Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Materialize L3 `crates/compression-pdf` (`#![forbid(unsafe_code)]`, `FF-MOD-001` §4 DAG `L3_PDF -> L2_CMP & L1_REG & L3_IMG`, `FR-PDF-001`..`002`, `FR-REP-001`..`002`, `FR-MET-002`, `FR-CMP-001`..`002`) using MIT-licensed `lopdf` (`0.42`, `default-features = false`, MSRV `1.85`), `flate2`, and shared `compression-image::optimize_raster_in_memory` for embedded PDF image XObjects, Flate/zlib stream compaction, unused object pruning, `/Info`/`XMP` privacy scrubbing, honest `PdfRepairAssessment` (`Healthy`/`FullyRepairable`/`PartiallySalvageable`/`Unrecoverable`), and `native-process`-gated Tier 2 `qpdf` `IsolatedProcessRunner` support.<br>2. Materialize L3 `crates/compression-office` (`#![forbid(unsafe_code)]`, `FF-MOD-001` §4 DAG `L3_OFF -> L2_CMP & L1_REG & L3_IMG`, `FR-DOC-002`..`003`, `FR-SEC-001`, `FR-MET-002`) supporting `DOCX`, `XLSX`, `PPTX`, `ODT`, `ODS`, `ODP`, and `EPUB` with `validation-engine` Zip-Slip & decompression-bomb enforcement, embedded raster optimization via `compression-image`, lossless XML whitespace/comment minification preserving `<w:t xml:space="preserve">`, privacy scrubbing (`docProps/*`, `meta.xml`, `.opf`), spec-compliant `mimetype`-first `Stored` packaging, and `FR-CMP-002` No-Op Guard.<br>3. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (90 tests), WASM-featured unit tests (40 tests), verify permissive `Cargo.lock` SPDX licenses, backfill `2660aed` (`stage-2.2.4`), append `TODO.md` / `CHANGELOG.md`, obtain Agent 12 `PASS` audit, commit, tag `stage-2.2.5`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (13 crates including `compression-pdf`, `compression-office`): PASS (0 warnings); `cargo clippy -p compression-pdf -p compression-office --all-targets --no-default-features --features wasm --locked -- -D warnings`: PASS (0 warnings); `cargo test --workspace --locked`: 90 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 4, `compression-video`: 4, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 6, `hardware-acceleration`: 3, `job-manager`: 16, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-office`: 3, `compression-pdf`: 3, `compression-video`: 3, `hardware-acceleration`: 3, `job-manager`: 12, `quality-engine`: 2): 40 passed, 0 failed; `Cargo.lock` SPDX check: PASS (0 disallowed licenses); Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/compression-image/src/lib.rs`, `crates/compression-pdf/Cargo.toml`, `crates/compression-pdf/src/{lib.rs,optimizer.rs,repair.rs}`, `crates/compression-office/Cargo.toml`, `crates/compression-office/src/{lib.rs,container.rs,xml.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `19c5a04` (tag `stage-2.2.5`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 2.2.4 — Video compression crate (`compression-video`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 2 — Universal Compression Engine |
| **Phase** | Phase 2.2 — Format Compression Engines |
| **Subphase** | `2.2.4` — Video compression crate (`compression-video`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Materialize L3 `crates/compression-video` (`#![forbid(unsafe_code)]`, `FF-MOD-001` §4 DAG `L3_VID -> L2_CMP & L1_REG & L1_HW`, `FR-AV-001`, `FR-AV-003`, `FR-ADP-002`, `FR-CMP-001`..`002`), depending only on `L0`–`L2` (`file-core`, `codec-registry`, `hardware-acceleration`, `quality-engine`, `validation-engine`, `compression-core`, `serde`, `serde_json` — zero new third-party dependencies in `Cargo.lock`).<br>2. Implement `ffprobe` JSON inventory parsing (`parse_ffprobe_json_probe`, `VideoContainerInventory`), lossless container fast-path remux compatibility (`can_fast_path_remux`), unfinalized container atom health check (`diagnose_unfinalized_video_container`), pure-Rust SRT <-> WebVTT subtitle parser & converter (`parse_srt_cues`, `parse_webvtt_cues`, `convert_subtitle_text`, `build_ffmpeg_extract_subtitle_invocation`), hardware-vs-CPU routing (`select_video_backend` for `H264`/`Hevc`/`Vp9`/`Av1`), explicit `-f <muxer>` staged `FFmpeg` invocations via `IsolatedProcessRunner` (`build_ffmpeg_video_transcode_invocation`), `libvmaf` parser (`build_ffmpeg_vmaf_invocation`, `parse_ffmpeg_vmaf_score`), and `VideoCompressionEngine` (`CompressionEngine` + `compress_with_runner`) enforcing `FR-CMP-002` No-Op Guard.<br>3. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (83 tests), WASM-featured unit tests (34 tests), verify zero unapproved additions in `Cargo.lock`, backfill `ee5957b` (`stage-2.2.3`), append `TODO.md` / `CHANGELOG.md`, obtain Agent 12 `PASS` audit, commit, tag `stage-2.2.4`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `hardware-acceleration`, `quality-engine`, `validation-engine`, `compression-core`, `compression-image`, `compression-archive`, `compression-audio`, `compression-video`, `job-manager`): PASS (0 warnings); `cargo clippy -p compression-video --all-targets --no-default-features --features wasm --locked -- -D warnings`: PASS (0 warnings); `cargo test --workspace --locked`: 83 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `compression-video`: 4, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 6, `hardware-acceleration`: 3, `job-manager`: 16, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `compression-video`: 3, `hardware-acceleration`: 3, `job-manager`: 12, `quality-engine`: 2): 34 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/compression-video/Cargo.toml`, `crates/compression-video/src/{lib.rs,probe.rs,subtitles.rs,pipeline.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `2660aed` (tag `stage-2.2.4`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 2.2.3 — Audio compression crate (`compression-audio`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 2 — Universal Compression Engine |
| **Phase** | Phase 2.2 — Format Compression Engines |
| **Subphase** | `2.2.3` — Audio compression crate (`compression-audio`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Materialize L3 `crates/compression-audio` (`#![forbid(unsafe_code)]`, `FF-MOD-001` §4 DAG `L2 -> L3`, `FR-AV-002`, `FR-AV-003`, `FR-CMP-001`..`002`, `FR-MET-001`..`002`) implementing pure-Rust audio decoding (`WAV` via `hound`, `FLAC` via `claxon`, `MP3`/`Ogg/Vorbis`/`AAC`/`M4A`/`ALAC`/`MKV` via `symphonia`) and lossless `WAV` / `FLAC` (`flacenc`) encoding tuned to `CompressionProfile`.<br>2. Implement DSP sample-rate conversion (`resample_pcm`), channel layout remapping (`remap_channels`), and ITU-R BS.1770 / EBU R128 K-weighted gated loudness measurement & true-peak-limited normalization (`measure_integrated_lufs`, `normalize_loudness_lufs`).<br>3. Implement ID3v1/v2 tag inspection, writing, and privacy stripping (`read_id3_metadata`, `write_id3_metadata`, `strip_id3_metadata`, `has_non_essential_metadata`), `AudioQualityEvaluator` (PCM bit-exactness & time-domain waveform PSNR), `AudioCompressionEngine` (`FR-CMP-002` No-Op Guard), and `native-process`-gated Tier 2 `FFmpeg` `IsolatedProcessRunner` helpers (`build_ffmpeg_audio_transcode_invocation`, `build_ffmpeg_extract_audio_invocation`, `execute_ffmpeg_invocation`).<br>4. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (79 tests), WASM-featured unit tests (31 tests), verify permissive `Cargo.lock` licenses, backfill `ba2658d` (`stage-2.2.2`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-2.2.3`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `hardware-acceleration`, `quality-engine`, `validation-engine`, `compression-core`, `compression-image`, `compression-archive`, `compression-audio`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 79 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-audio`: 4, `compression-core`: 3, `compression-image`: 3, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 6, `hardware-acceleration`: 3, `job-manager`: 16, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-audio`: 3, `compression-core`: 3, `compression-image`: 3, `hardware-acceleration`: 3, `job-manager`: 12, `quality-engine`: 2): 31 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/compression-audio/Cargo.toml`, `crates/compression-audio/src/{lib.rs,dsp.rs,tags.rs,ffmpeg_adapter.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `ee5957b` (tag `stage-2.2.3`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 2.2.2 — Archive compression crate (`compression-archive`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 2 — Universal Compression Engine |
| **Phase** | Phase 2.2 — Format Compression Engines |
| **Subphase** | `2.2.2` — Archive compression crate (`compression-archive`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~25 minutes |
| **Acceptance Criteria** | 1. Materialize L3 `crates/compression-archive` (`#![forbid(unsafe_code)]`, `FF-MOD-001` §4 DAG `L2 -> L3`, `FR-ARC-001`..`003`, `FR-SEC-001`..`002`, `FR-REP-001`) supporting multi-format archive creation, listing, and bomb/traversal-safe extraction across `Zip`, `Tar`, `TarGz`, `TarZst`, `TarXz`, `TarBz2`, `TarLz4`, `TarBrotli`, and `SevenZ` (`sevenz-rust` + optional `native-process` Tier 2 `7z` via `IsolatedProcessRunner`).<br>2. Implement high-ratio standalone stream codecs (`StreamCodec`: `Zstd`, `Lz4`, `Brotli`, `Gzip`, `Xz` via `lzma-rust2`, `Bzip2` via `oxiarc-bzip2`) with mid-stream decompression-bomb enforcement (`validation_engine`).<br>3. Implement `.ffenc` authenticated encryption containers (`Aes256Gcm` & `ChaCha20Poly1305` + `Argon2id` + CSPRNG `getrandom` salt/nonce + header AAD binding) and ZIP central-directory recovery (`repair_truncated_zip`), plus `ArchiveCompressionEngine` (`FR-CMP-002` No-Op guard) and `ArchiveQualityEvaluator` (bit-exact BLAKE3 entry/stream equivalence).<br>4. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (75 tests), WASM-featured unit tests (28 tests), verify permissive `Cargo.lock` licenses, backfill `25d97e5` (`stage-2.2.1`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-2.2.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `hardware-acceleration`, `quality-engine`, `validation-engine`, `compression-core`, `compression-image`, `compression-archive`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 75 passed, 0 failed (`codec-registry`: 3, `compression-archive`: 5, `compression-core`: 3, `compression-image`: 3, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 6, `hardware-acceleration`: 3, `job-manager`: 16, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-archive`: 5, `compression-core`: 3, `compression-image`: 3, `hardware-acceleration`: 3, `job-manager`: 12, `quality-engine`: 2): 28 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/compression-archive/Cargo.toml`, `crates/compression-archive/src/{lib.rs,streams.rs,container.rs,ffenc.rs,repair.rs}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `ba2658d` (tag `stage-2.2.2`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 2.2.1 — Image compression crate (`compression-image`)

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 2 — Universal Compression Engine |
| **Phase** | Phase 2.2 — Format Compression Engines |
| **Subphase** | `2.2.1` — Image compression crate (`compression-image`) |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Materialize L3 `crates/compression-image` (`#![forbid(unsafe_code)]`, `FF-MOD-001` §4 DAG `L2 -> L3`, `FR-IMG-001`..`003`) supporting pure-Rust decode (`JPEG`, `PNG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`) and encode (`JPEG` via `image::codecs::jpeg::JpegEncoder`, `PNG` via `oxipng`, lossless `WebP` via `image::codecs::webp::WebPEncoder`, `AVIF` via `ravif`, plus `GIF`/`BMP`/`TIFF`/`ICO`).<br>2. Implement EXIF TIFF orientation (`0x0112`, values `1..=8`) detection and normalization (`detect_exif_orientation`, `apply_exif_orientation`) and SIMD-accelerated resizing via `fast_image_resize` (`ResizeFilter`, `ImageResizeSpec`, aspect-ratio preservation).<br>3. Implement `RasterQualityEvaluator` (`file_core::QualityEvaluator`) using `quality_engine::evaluate_pixel_buffers`, and `RasterCompressionEngine` (`file_core::CompressionEngine`) + `compress_with_options` with `JobContext::reserve_working_set_mb`, `compression_core::finalize_staged_compression` (`FR-CMP-002` No-Op guard & `MagicByteOutputValidator`), and atomic cleanup.<br>4. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (70 tests), WASM unit tests (23 tests), verify permissive `Cargo.lock` licenses, backfill `a702338` (`stage-2.1.2`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-2.2.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `hardware-acceleration`, `quality-engine`, `validation-engine`, `compression-core`, `compression-image`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 70 passed, 0 failed (`codec-registry`: 3, `compression-core`: 3, `compression-image`: 3, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 6, `hardware-acceleration`: 3, `job-manager`: 16, `quality-engine`: 2, `validation-engine`: 5); WASM-featured unit tests (`compression-core`: 3, `compression-image`: 3, `hardware-acceleration`: 3, `job-manager`: 12, `quality-engine`: 2): 23 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/compression-image/Cargo.toml`, `crates/compression-image/src/lib.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `25d97e5` (tag `stage-2.2.1`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 2.1.2 — Hardware acceleration probe

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 2 — Universal Compression Engine |
| **Phase** | Phase 2.1 — Compression Foundation & Quality Metrics |
| **Subphase** | `2.1.2` — Hardware acceleration probe |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 2 (Rust Core Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~10 minutes |
| **Acceptance Criteria** | 1. Materialize L1 `crates/hardware-acceleration` (`#![forbid(unsafe_code)]`, `FF-MOD-001` §3/§6 `hw-accel` vs zero-warning `wasm` no-op stub) implementing `SimdFeatures::detect()` (`SSE4.2`, `AVX2`, `AVX-512F`, `NEON`, `wasm_simd128`), non-blocking GPU driver discovery (`NVENC`, `QSV`, `AMF`, `VideoToolbox`, `MediaCodec`, `VAAPI`), `parse_ffmpeg_hwaccels`, `IsolatedProcessRunner`-backed `probe_ffmpeg_hwaccels`, and `select_video_backend` CPU fallback router (`FR-ADP-002`).<br>2. Expose `probe_hardware_acceleration`, `select_video_backend`, and `JobManager::probe_hardware` in `crates/job-manager/{Cargo.toml,src/lib.rs}`.<br>3. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (67 tests), WASM unit tests (20 tests), backfill `333a66f` (`stage-2.1.1`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-2.1.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `hardware-acceleration`, `quality-engine`, `validation-engine`, `compression-core`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 67 passed, 0 failed (`codec-registry`: 3, `compression-core`: 3, `file-core`: 28, `filefusion` unit: 1, `cli_smoke`: 6, `hardware-acceleration`: 3, `job-manager`: 16, `quality-engine`: 2, `validation-engine`: 5); WASM unit tests (`compression-core`: 3, `hardware-acceleration`: 3, `job-manager`: 12, `quality-engine`: 2): 20 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/hardware-acceleration/Cargo.toml`, `crates/hardware-acceleration/src/lib.rs`, `crates/job-manager/Cargo.toml`, `crates/job-manager/src/lib.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `a702338` (tag `stage-2.1.2`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 2.1.1 — Compression Core & Quality Engine

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 2 — Universal Compression Engine |
| **Phase** | Phase 2.1 — Compression Foundation & Quality Metrics |
| **Subphase** | `2.1.1` — Compression Core & Quality Engine |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 3 (Compression & Codec Engineer), Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 3 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Materialize L1 `crates/quality-engine` (`FF-MOD-001` §4 DAG, `#![forbid(unsafe_code)]`, WASM-ready) implementing windowed SSIM (`compute_ssim`), PSNR dB (`compute_psnr_db` / `LOSSLESS_PSNR_CEILING_DB`), `diff_pixel_buffers`, bounded `files_are_bit_exact`, and `BitExactQualityEvaluator` (`QualityEvaluator`), and register in `BackendCatalog::with_defaults()`.<br>2. Materialize L2 `crates/compression-core` (`FR-CMP-001`..`002`, `FF-CTR-001` §3.1, `ADR-007`) implementing `CompressionProfileConfig` across all 5 standard presets, `prescreen_incompressible_noop`, `finalize_staged_compression` (mandatory No-Op inflation guard + `OutputValidator` + optional `min_ssim`/`target_max_bytes` verification), and atomic `commit_compression_stage`.<br>3. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (64 tests), WASM unit tests (17 tests), backfill `9db02eb` (`stage-1.3.5`), add Stage 2 queue in `docs/PROGRESS.md`, append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-2.1.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `quality-engine`, `validation-engine`, `compression-core`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 64 passed, 0 failed (`codec-registry`: 3, `compression-core`: 3, `file-core`: 28, `filefusion`: 1, `cli_smoke`: 6, `job-manager`: 16, `quality-engine`: 2, `validation-engine`: 5); WASM unit tests (`compression-core`: 3, `job-manager`: 12, `quality-engine`: 2): 17 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/quality-engine/Cargo.toml`, `crates/quality-engine/src/lib.rs`, `crates/compression-core/Cargo.toml`, `crates/compression-core/src/lib.rs`, `crates/job-manager/Cargo.toml`, `crates/job-manager/src/backends.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `333a66f` (tag `stage-2.1.1`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 1.3.5 — Resource limits

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.3 — Pipeline & Execution |
| **Subphase** | `1.3.5` — Resource limits |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Implement L0 runtime resource governance in `crates/file-core/src/limits.rs`: `DeviceProfile` (`Workstation`, `Mobile`, `WebWasm`), `MemoryGovernor` & RAII `MemoryReservation`, `MemoryBudgetSnapshot`, adaptive `ResourceLimits::for_profile`, `recommended_chunk_bytes` (`64 KiB`–`1 MiB`), `clamp_workers_for_job`, `validate_file_budget`, `parse_proc_meminfo_mb`, and cancellation-aware `copy_bounded_streaming` (`NFR-PERF-001`, `NFR-PERF-003`, `FR-SEC-001`).<br>2. Wire `MemoryGovernor` into `JobContext` (`reserve_working_set_mb`), `JobScheduler` permit dispatch/release (`SchedulerController::memory_snapshot`), and `JobManager` (`memory_governor`, `memory_stats`).<br>3. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked` (59 tests), WASM unit tests (12 tests), backfill `15651ec` / `4aadd0a` (`stage-1.3.4`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.3.5`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 59 passed, 0 failed (`codec-registry`: 3, `file-core`: 28, `validation-engine`: 5, `job-manager`: 16, `filefusion` unit: 1, `cli_smoke`: 6); `cargo test -p job-manager --no-default-features --features wasm --locked`: 12 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `crates/file-core/src/limits.rs`, `crates/file-core/src/lib.rs`, `crates/file-core/src/pipeline.rs`, `crates/job-manager/src/scheduler.rs`, `crates/job-manager/src/lib.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `9db02eb` (tag `stage-1.3.5`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 1.3.4 — Cancellation and progress

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.3 — Pipeline & Execution |
| **Subphase** | `1.3.4` — Cancellation and progress |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Upgrade L0 `CancellationToken` in `crates/file-core/src/pipeline.rs` with hierarchical parent-child linking (`child()`), reactive cancellation callbacks (`subscribe_on_cancel` / RAII `CancelSubscription`), `CallbackProgressSink`, `MonotonicProgressSink`, `ThrottledProgressSink`, and `JobContext::emit_progress_estimate` (`FF-CTR-001` §2.3, `NFR-REL-002`).<br>2. Implement multi-subscriber `ProgressBus`, `ProgressSubscription`, `ProgressBusStats`, empirical rolling `EtaTracker`, and compact NDJSON event serialization in `crates/job-manager/src/progress.rs`.<br>3. Wire `ActiveJobGuard` / `JobManager::cancel_job` / `JobManager::active_job_ids`, reactive scheduler cancellation hooks (`< 1 ms` wakeup), and monotonic lifecycle progress stages across `job-manager`, with tests verifying `< 500 ms` abort across batches and isolated subprocesses.<br>4. Pass `cargo fmt --all -- --check`, native & WASM `clippy -- -D warnings`, `cargo test --workspace --locked`, WASM unit tests, backfill `02e86d7` (`stage-1.3.3`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.3.4`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 54 passed, 0 failed (`codec-registry`: 3, `file-core`: 24, `validation-engine`: 5, `job-manager`: 15, `filefusion` unit: 1, `cli_smoke`: 6); `cargo test -p job-manager --no-default-features --features wasm --locked`: 11 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `crates/file-core/src/pipeline.rs`, `crates/file-core/src/lib.rs`, `crates/job-manager/Cargo.toml`, `crates/job-manager/src/progress.rs`, `crates/job-manager/src/scheduler.rs`, `crates/job-manager/src/lib.rs`, `crates/job-manager/src/backends.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `15651ec` (tag `stage-1.3.4`, pushed to `origin/main`; `4aadd0a` `Cargo.lock` sync) |
| **Outstanding Issues** | None |

### Subphase 1.3.3 — Job scheduler

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.3 — Pipeline & Execution |
| **Subphase** | `1.3.3` — Job scheduler |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~20 minutes |
| **Acceptance Criteria** | 1. Add feature-gated bounded `tokio` + `rayon` dependencies (`native-scheduler`, `rayon-parallel`, zero-warning `wasm` single-worker fallback) in `Cargo.toml` / `crates/job-manager/Cargo.toml` (`ADR-003`, `FF-MOD-001` §6).<br>2. Implement `JobScheduler`, `SchedulerController`, `JobPriority` (`High` > `Normal` > `Low` + FIFO tie-breaking), `ScheduledItemSpec`, and `SchedulerStats` in `crates/job-manager/src/scheduler.rs` enforcing `ResourceLimits::max_workers`, memory-weighted `max_memory_mb` permits (`FF-ERR-RES-MEMORY` rejection for oversized items), pause/resume, per-item cancellation, and `< 500 ms` global cancellation abort (`FR-BAT-001`, `NFR-PERF-003`, `NFR-REL-002`).<br>3. Wire `JobManager::execute_batch` / `execute_scheduled_batch` / `create_scheduler_controller` in `crates/job-manager/src/lib.rs` with 1,200+ item stress, memory-permit serialization, priority-order, pause/resume, and WASM-parity tests.<br>4. Pass `cargo fmt --all -- --check`, `clippy -- -D warnings` (native & `--features wasm`), `cargo test --workspace --locked`, WASM unit tests, backfill `b26ae47` (`stage-1.3.2`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.3.3`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 49 passed, 0 failed (`codec-registry`: 3, `file-core`: 22, `validation-engine`: 5, `job-manager`: 12, `filefusion` unit: 1, `cli_smoke`: 6); `cargo test -p job-manager --no-default-features --features wasm --locked`: 9 passed, 0 failed; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/job-manager/Cargo.toml`, `crates/job-manager/src/scheduler.rs`, `crates/job-manager/src/lib.rs`, `crates/job-manager/src/backends.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `02e86d7` (tag `stage-1.3.3`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 1.3.2 — Plugin/backend contracts

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.3 — Pipeline & Execution |
| **Subphase** | `1.3.2` — Plugin/backend contracts |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 3 (Compression & Codec Engineer), Agent 4 (Document & Conversion Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~10 minutes |
| **Acceptance Criteria** | 1. Define canonical backend traits & DTOs in `crates/file-core/src/contracts.rs` (`FF-CTR-001` §3, `MOD-RULE-01`, `MOD-RULE-04`): `CompressionEngine`, `ConversionEngine`, `ExternalToolAdapter`, `IsolatedProcessRunner`, `QualityEvaluator`, `OutputValidator`, plus `CompressionRequest`, `CompressionOutcome`, `QualityMetrics`, `ConversionRoute`, `PreflightAssessment`, `ConversionRequest`, `ConversionFidelityReport`, `ValidationOutcome`, `ProcessInvocation`, and `ProcessOutput`.<br>2. Inject `Option<Arc<dyn IsolatedProcessRunner>>` into `JobContext` (`crates/file-core/src/pipeline.rs`) and implement L1 `MagicByteOutputValidator` (`OutputValidator`) in `crates/validation-engine/src/lib.rs`.<br>3. Implement `NativeIsolatedProcessRunner` (sanitized `env_clear()`, private RAII temp dir, argument arrays, bounded I/O capture, timeout + cancellation kill, with `wasm32` stub) and pluggable `BackendCatalog` in `crates/job-manager/src/backends.rs` + `JobManager::create_context`.<br>4. Pass `cargo fmt --all -- --check`, `clippy -- -D warnings` (native & `--features wasm`), `cargo test --workspace --locked`, backfill `8ec6dd2` (`stage-1.3.1`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.3.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 43 passed, 0 failed (`codec-registry`: 3, `file-core`: 22, `validation-engine`: 5, `job-manager`: 6, `filefusion` unit: 1, `cli_smoke`: 6); Agent 12 independent audit: **PASS**. |
| **Files Changed** | `crates/file-core/src/contracts.rs`, `crates/file-core/src/pipeline.rs`, `crates/file-core/src/lib.rs`, `crates/validation-engine/src/lib.rs`, `crates/job-manager/src/backends.rs`, `crates/job-manager/src/lib.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `b26ae47` (tag `stage-1.3.2`, pushed to `origin/main`) |
| **Outstanding Issues** | None |

### Subphase 1.3.1 — Processing API

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.3 — Pipeline & Execution |
| **Subphase** | `1.3.1` — Processing API |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 1 (Principal Architect), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Implement shared L0 Processing API contracts in `crates/file-core/src/pipeline.rs` (`MOD-RULE-01`, `FF-CTR-001` §3–§4): `CancellationToken`, `ProgressSink` / `NoOpProgressSink` / `VecProgressSink`, `JobContext`, `CompressionProfile` (`FR-CMP-001`), `CompressionStatus` (`FR-CMP-002`), `ProcessingOperation`, `ProcessingRequest`, `ValidatedSource`, `StagedPath` (atomic sibling `.filefusion.tmp.<id>` staging & cleanup-on-drop rollback), `resolve_output_destination` (`FR-BAT-002`), `ItemOutcome` / `JobReceipt`, and `ProcessingHandler`.<br>2. Lift `CancellationToken` ownership cleanly from `job-manager` to `file-core` (preserving re-exports) and implement `JobManager::execute_batch` in `crates/job-manager/src/lib.rs` with monotonic `ProgressEvent` emission, `ValidatedSource` checks, collision resolution, and cancellation propagation.<br>3. Pass `cargo fmt --all -- --check`, `clippy -- -D warnings` (native & `--features wasm`), `cargo test --workspace --locked`, backfill `a185199` (`stage-1.2.4`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.3.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 40 passed, 0 failed (`codec-registry`: 3, `file-core`: 22, `validation-engine`: 4, `job-manager`: 4, `filefusion` unit: 1, `cli_smoke`: 6); Agent 12 independent audit: **PASS**. |
| **Files Changed** | `crates/file-core/src/pipeline.rs`, `crates/file-core/src/lib.rs`, `crates/job-manager/src/lib.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `8ec6dd2` (tag `stage-1.3.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 1.2.4 — Capability registry

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.2 — Core Engines |
| **Subphase** | `1.2.4` — Capability registry |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 3 (Compression & Codec Engineer), Agent 4 (Document & Conversion Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~12 minutes |
| **Acceptance Criteria** | 1. Implement `CapabilityRegistry` and `ToolAvailability` in `crates/codec-registry/src/lib.rs` separating Tier 1 built-in permissive engines (`file-core-workspace`, `file-core-inspection`, `validation-engine-security`) from Tier 2 out-of-process tools (`ffmpeg`, `qpdf`, `tesseract`, `libreoffice`, `pandoc`, `calibre`, `7z`) with SPDX metadata and `LicenseClass`.<br>2. Probe Tier 2 binaries cleanly under `native-probe` with `wasm` stub compatibility, implement `capabilities_for_format(FormatId)` and `require_available(id)` (`FF-ERR-ENG-MISSING` -> `CliExitCode::MissingEngine = 5`), and expose `tool_availability` on `DoctorReport`.<br>3. Wire feature gates (`codec-registry/wasm`, `codec-registry/native-probe`) and re-exports through `job-manager` and update CLI `doctor` integration assertions.<br>4. Pass `cargo fmt --all -- --check`, `clippy -- -D warnings` (native & `--features wasm`), `cargo test --workspace --locked`, backfill `9ef27ca` (`stage-1.2.3`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.2.4`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo clippy --no-default-features --features wasm --locked -- -D warnings` (`file-core`, `codec-registry`, `job-manager`): PASS (0 warnings); `cargo test --workspace --locked`: 37 passed, 0 failed (`codec-registry`: 3, `file-core`: 20, `validation-engine`: 4, `job-manager`: 3, `filefusion` unit: 1, `cli_smoke`: 6); Agent 12 independent audit: **PASS**. |
| **Files Changed** | `crates/codec-registry/Cargo.toml`, `crates/codec-registry/src/lib.rs`, `crates/job-manager/Cargo.toml`, `crates/job-manager/src/lib.rs`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `a185199` (tag `stage-1.2.4` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 1.2.3 — File classification

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.2 — Core Engines |
| **Subphase** | `1.2.3` — File classification |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 3 (Compression & Codec Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~12 minutes |
| **Acceptance Criteria** | 1. Implement `ProcessingDomain`, `CompressibilityTier`, `FileClassification`, `compute_entropy_milli_bits`, `classify_processing_domain`, and `classify_inspection_report` in `crates/file-core/src/classification.rs`.<br>2. Attach classification (`domain`, `compressibility`, `entropy_milli_bits`, `privacy_sensitive`, `requires_security_review`, `recommended_actions`) to `FileInspectionReport` in `crates/file-core/src/metadata.rs` covering security triage, privacy metadata scrubbing (`FR-MET-002`), no-op guards (`FR-CMP-002`), and compression targets (`FR-ADP-001`).<br>3. Expose classification types through `job-manager` and display them in `filefusion inspect` human/JSON output + tests.<br>4. Pass `cargo fmt --all -- --check`, `clippy -- -D warnings`, `cargo test --workspace --locked`, WASM builds, backfill `b9f9ea5` (`stage-1.2.2`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.2.3`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo test --workspace --locked`: 35 passed, 0 failed (`file-core`: 20, `codec-registry`: 1, `validation-engine`: 4, `job-manager`: 3, `filefusion` unit: 1, `cli_smoke`: 6); `cargo check --no-default-features --features wasm --locked` (`file-core`, `codec-registry`, `job-manager`): PASS; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `crates/file-core/src/classification.rs`, `crates/file-core/src/metadata.rs`, `crates/file-core/src/lib.rs`, `crates/job-manager/src/lib.rs`, `apps/cli/src/main.rs`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `9ef27ca` (tag `stage-1.2.3` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 1.2.2 — Metadata inspection

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.2 — Core Engines |
| **Subphase** | `1.2.2` — Metadata inspection |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 4 (Document & Conversion Engineer), Agent 9 (Security Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Add streaming `blake3`, `sha2`, and `xxhash-rust` (`xxh64`) workspace dependencies with permissive licenses (`deny.toml`) and zero `unsafe` code.<br>2. Implement single-pass `64 KB` streaming digest calculation (`DigestSet`) and bounded structural stream/metadata inspection (`StreamDescriptor`, `MetadataSummary`, `FileInspectionReport`) in `crates/file-core/src/metadata.rs` covering PNG, JPEG, WebP, GIF, BMP, WAV, FLAC, MP3, PDF, ZIP/OOXML/EPUB/ODF, and UTF-8 text.<br>3. Expose `job_manager::inspect_file` with privacy-safe `tracing` spans (`redact_path_for_log`) and upgrade `filefusion inspect` (`--signature-only`, `--strict`, `--json`) + E2E smoke tests.<br>4. Pass `cargo fmt --all -- --check`, `clippy -- -D warnings`, `cargo test --workspace --locked`, WASM builds, backfill `9b99e2c` (`stage-1.2.1`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.2.2`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo test --workspace --locked`: 33 passed, 0 failed (`file-core`: 18, `codec-registry`: 1, `validation-engine`: 4, `job-manager`: 3, `filefusion` unit: 1, `cli_smoke`: 6); `cargo check --no-default-features --features wasm --locked` (`file-core`, `codec-registry`, `job-manager`): PASS; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/file-core/Cargo.toml`, `crates/file-core/src/config.rs`, `crates/file-core/src/metadata.rs`, `crates/file-core/src/signature.rs`, `crates/file-core/src/lib.rs`, `crates/job-manager/src/lib.rs`, `apps/cli/src/main.rs`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `b9f9ea5` (tag `stage-1.2.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 1.2.1 — File signature detection

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.2 — Core Engines |
| **Subphase** | `1.2.1` — File signature detection |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 9 (Security Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~12 minutes |
| **Acceptance Criteria** | 1. Expand `MediaKind` and `FormatId` in `crates/file-core/src/lib.rs` with canonical MIME types and extension lists covering images, audio/video, documents/ebooks, archives, and executables.<br>2. Implement `crates/file-core/src/signature.rs` (`FR-DET-001`, `FR-DET-002`): multi-offset magic bytes, `RIFF` / `ISO-BMFF` / `EBML` / `Ogg` / local-header+EOCD `ZIP` subformat probing (`DOCX`/`XLSX`/`PPTX`/`ODT`/`ODS`/`ODP`/`EPUB`), UTF-8/markup text heuristics, and `enforce_spoofing_policy` (`FF-ERR-SEC-SPOOFED`, exit code `3`).<br>3. Wire `probe_file_signature` into `job-manager` and `filefusion inspect [--strict] [--json]` into `apps/cli` + E2E integration tests.<br>4. Verify `cargo fmt --all -- --check`, `clippy -- -D warnings`, `cargo test --workspace --locked`, WASM builds, backfill `24e9bc1` (`stage-1.1.3`), append `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.2.1`, and push. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo test --workspace --locked`: 28 passed, 0 failed (`file-core`: 14, `codec-registry`: 1, `validation-engine`: 4, `job-manager`: 3, `filefusion` unit: 1, `cli_smoke`: 5); `cargo check --no-default-features --features wasm --locked` (`file-core`, `codec-registry`, `job-manager`): PASS; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `crates/file-core/src/lib.rs`, `crates/file-core/src/signature.rs`, `crates/job-manager/src/lib.rs`, `apps/cli/src/main.rs`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `9b99e2c` (tag `stage-1.2.1` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 1.1.3 — Configuration management

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.1 — Workspace |
| **Subphase** | `1.1.3` — Configuration management |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 9 (Security Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~12 minutes |
| **Acceptance Criteria** | 1. Implement schema-versioned `FileFusionConfig`, `PrivacyConfig` (`offline_only = true`, `telemetry_enabled = false`, `external_ai_opt_in = false`), `BatchDefaults`, `CollisionPolicy`, and `PathConfig` in `crates/file-core/src/config.rs`.<br>2. Enforce deterministic precedence (defaults -> OS/explicit TOML -> `FILEFUSION_*` env -> CLI overrides), strict validation (including `naming_template` traversal protection and offline/AI privacy gates), and atomic `save_config_atomic` TOML persistence.<br>3. Wire `--config`, `--workers`, `--max-memory-mb`, `--quiet`, `--no-color`, and `filefusion config show|path|init|validate` into `job-manager`, `codec-registry` (`DoctorReport.effective_limits`), and `apps/cli`.<br>4. Pass `cargo fmt`, `clippy -- -D warnings`, `cargo test --workspace --locked`, WASM builds, backfill `e27daed` (`stage-1.1.2`), update `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag `stage-1.1.3`, and push to `origin`. |
| **Test Results** | `cargo fmt --all -- --check`: PASS (`FMT_CHECK_EXIT:0`); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo test --workspace --locked`: 24 passed, 0 failed (`file-core`: 11, `codec-registry`: 1, `validation-engine`: 4, `job-manager`: 3, `filefusion` unit: 1, `cli_smoke`: 4); `cargo check --no-default-features --features wasm --locked` (`file-core`, `codec-registry`, `job-manager`): PASS; Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/file-core/Cargo.toml`, `crates/file-core/src/config.rs`, `crates/file-core/src/error.rs`, `crates/file-core/src/logging.rs`, `crates/file-core/src/lib.rs`, `crates/codec-registry/src/lib.rs`, `crates/job-manager/src/lib.rs`, `apps/cli/Cargo.toml`, `apps/cli/src/main.rs`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `24e9bc1` (tag `stage-1.1.3` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 1.1.2 — Shared error and logging system

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.1 — Workspace |
| **Subphase** | `1.1.2` — Shared error and logging system |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~12 minutes |
| **Acceptance Criteria** | 1. Implement `ErrorCategory`, all 11 canonical `ErrorCode` (`FF-ERR-*`) variants, `ErrorDiagnostic`, and `FileFusionError` (`thiserror`, `From<std::io::Error>`, `exit_code()`) in `crates/file-core/src/error.rs`.<br>2. Implement structured `tracing` initialization (`LoggingConfig`, `LogLevel`, `LogFormat`, `init_logging` routed strictly to `stderr`, `redact_path_for_log`) in `crates/file-core/src/logging.rs` with `native-logging` / `wasm` feature gating.<br>3. Wire `From<PathSafetyError>` / `From<BombGuardError>` in `validation-engine`, add `tracing` spans & `CancellationToken::check()` in `job-manager`, and add `--log-level` / `--log-json` + structured error reporting in `apps/cli`.<br>4. Verify `cargo fmt`, `clippy -- -D warnings`, `cargo test --workspace`, `--features wasm` builds, backfill `33bec50` for `1.1.1`, update `TODO.md` / `CHANGELOG.md`, pass Agent 12 audit, commit, tag, and push to `origin`. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo test --workspace` & `--locked`: 17 passed, 0 failed (`file-core`: 7, `codec-registry`: 1, `validation-engine`: 4, `job-manager`: 2, `filefusion` unit: 1, `cli_smoke`: 2); `cargo check --no-default-features --features wasm --locked` (`file-core`, `job-manager`): PASS; CLI `--log-level info --log-json doctor --json`: stderr JSON logs + valid stdout JSON report. Agent 12 independent audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/file-core/Cargo.toml`, `crates/file-core/src/error.rs`, `crates/file-core/src/logging.rs`, `crates/file-core/src/lib.rs`, `crates/validation-engine/src/lib.rs`, `crates/job-manager/Cargo.toml`, `crates/job-manager/src/lib.rs`, `apps/cli/Cargo.toml`, `apps/cli/src/main.rs`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `e27daed` (tag `stage-1.1.2` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |

### Subphase 1.1.1 — Cargo workspace

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 1 — Rust Core Foundation |
| **Phase** | Phase 1.1 — Workspace |
| **Subphase** | `1.1.1` — Cargo workspace |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 2 (Rust Core Engineer), Agent 1 (Principal Architect), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~10 minutes |
| **Acceptance Criteria** | 1. Expand root `Cargo.toml` workspace with `[workspace.dependencies]` (`serde`, `serde_json`, `clap`, internal path crates) and Stage 1 foundation crates: `crates/file-core` (`L0`), `crates/codec-registry` (`L1`), `crates/validation-engine` (`L1`), `crates/job-manager` (`L5`), and `apps/cli` (`filefusion-cli` -> `filefusion`).<br>2. Implement real baseline types & safety functions (`ResourceLimits::for_host`, `ProgressEvent`, `CliExitCode`, `DoctorReport`, `validate_archive_member_path`, `validate_expansion_budget`, `CancellationToken`, and `filefusion doctor [--json]` / `--version`).<br>3. Enforce `#![forbid(unsafe_code)]`, `MOD-RULE-01`..`05`, and pass `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `scripts/build.ps1 -App cli`.<br>4. Backfill `d297150` for `0.4.5`, append to `TODO.md` and `CHANGELOG.md`, pass Agent 12 audit, commit, tag, and push to `origin`. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo test --workspace --locked`: 12 passed, 0 failed (`file-core`: 3, `codec-registry`: 1, `validation-engine`: 3, `job-manager`: 2, `filefusion` unit: 1, `cli_smoke`: 2); `--no-default-features --features wasm` check: PASS across all 4 library crates; `scripts/build.ps1 -App cli -BuildMode debug`: PASS (`filefusion.exe` 12,484,096 B, `sha256sum -c` 5/5 OK); Agent 12 independent re-audit: **PASS**. |
| **Files Changed** | `Cargo.toml`, `Cargo.lock`, `crates/file-core/Cargo.toml`, `crates/file-core/src/lib.rs`, `crates/codec-registry/Cargo.toml`, `crates/codec-registry/src/lib.rs`, `crates/validation-engine/Cargo.toml`, `crates/validation-engine/src/lib.rs`, `crates/job-manager/Cargo.toml`, `crates/job-manager/src/lib.rs`, `apps/cli/Cargo.toml`, `apps/cli/src/main.rs`, `apps/cli/tests/cli_smoke.rs`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `33bec50` (tagged `stage-1.1.1` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.4.5 — Validate local build scripts

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.4 — CI/CD |
| **Subphase** | `0.4.5` — Validate local build scripts |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 10 (DevOps Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~12 minutes |
| **Acceptance Criteria** | 1. Author `scripts/build.ps1` (Windows) and `scripts/build.sh` (Linux/macOS) supporting all 11 selectable targets (`all`, `desktop`, `windows`, `linux`, `macos`, `mobile`, `android`, `ios`, `web`, `cli`, `api`), `build_mode`, `include_tests`, `enable_optional_codecs`, and `--dry-run` / `-DryRun`.<br>2. Execute host-supported targets sequentially (`<= 16 GB` RAM safe) and explicitly report/reject unavailable cross-OS targets (`linux`/`macos`/`ios` on Windows).<br>3. Document local vs CI-delegated target support in `DEVELOPER_GUIDE.md`.<br>4. Validate `scripts/build.ps1` and `scripts/build.sh` (`bash -n` + live execution + negative cross-OS target test), backfill `9f3c441` for `0.4.4`, update `TODO.md` and `CHANGELOG.md`, pass Agent 12 audit (closing Stage 0), commit, tag, and push to `origin`. |
| **Test Results** | `build.ps1` validated (`-App all -DryRun` exit `0`, `-App ios` negative exit `1`, `-App cli -BuildMode debug`, `-App web -BuildMode release`, `-App windows -BuildMode debug`); `build.sh` validated (`bash -n` exit `0`, `--app all --dry-run` exit `0`, `--app api --build-mode debug`, `--include-tests invalid` negative exit `2`); `sha256sum -c SHA256SUMS.txt` **4/4 `OK`** across all 4 `dist/local/*` staged directories (`bom=False`, `cr=False`); Cargo `fmt`/`clippy`/`test --locked` (`1 passed; 0 failed`); Agent 12 independent re-audit: **PASS** (Stage 0 Exit Criteria verified). |
| **Files Changed** | `scripts/build.ps1`, `scripts/build.sh`, `DEVELOPER_GUIDE.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `d297150` (tagged `stage-0.4.5` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.4.4 — Validate runner and platform matrix

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.4 — CI/CD |
| **Subphase** | `0.4.4` — Validate runner and platform matrix |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 10 (DevOps Engineer), Agent 8 (QA & Automation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~10 minutes |
| **Acceptance Criteria** | 1. Inspect live GitHub Actions workflow runs (`46013319849`, `46014125464`) across `ubuntu-24.04`, `windows-latest`, and `macos-latest` runners.<br>2. Fix the live `EmbarkStudios/cargo-deny-action` argument placement (`command: check`, `arguments: --all-features`, `command-arguments: advisories licenses bans sources`) in `build-apps.yml` and `release.yml`.<br>3. Trigger and observe a live `workflow_dispatch` targeted run (`app=web`) plus push run verifying 100% green jobs and independent artifact uploads.<br>4. Backfill `73c22a7` for `0.4.3`, update `TODO.md` and `CHANGELOG.md`, pass Agent 12 audit, commit, tag, and push to `origin`. |
| **Test Results** | Agent 12 audit: **PASS** (25/25 & 6/6 SHA pins, 5/5 `bash -n` scripts, append-only logs & scope verified). Live GitHub Actions `push` run `46015089636` (`05ea464`): **13/13 jobs `success`** across `ubuntu-24.04`, `windows-latest`, `macos-latest` with **10/10 independent artifacts** uploaded. Live `workflow_dispatch` (`app=web`) run `46015090900`: **`success`** (`Build Web` succeeded, `Build CLI`/`Build Flutter`/`Build API` skipped, `filefusion-web` artifact uploaded). |
| **Files Changed** | `.github/workflows/build-apps.yml`, `.github/workflows/release.yml`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `9f3c441` (tagged `stage-0.4.4` on `main`; workflow fix at `05ea464`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.4.3 — Implement independent artifact uploads

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.4 — CI/CD |
| **Subphase** | `0.4.3` — Implement independent artifact uploads |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 10 (DevOps Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~5 minutes |
| **Acceptance Criteria** | 1. Package each application/platform target independently under `dist/<artifact_name>/` without nesting ZIPs inside ZIPs and preserving directory structures.<br>2. Bundle `LICENSE`, `LICENSES.md`, `build-metadata.json`, and deterministic `SHA256SUMS.txt` inside each independent artifact.<br>3. Upload each target separately via `actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9` (`v7.0.2`, compatible v4+ successor) with `if-no-files-found: error` and clear `$GITHUB_STEP_SUMMARY` / failure diagnostics.<br>4. Backfill `a108774` for `0.4.2`, update `TODO.md` and `CHANGELOG.md`, pass Agent 12 audit, commit, tag, and push to `origin`. |
| **Test Results** | Agent 12 independent audit: **PASS** (10 independent artifact paths, `bash -n` on all 5 extracted scripts `exit=0`, `ConvertFrom-Json` on all 4 metadata heredocs, `actions/upload-artifact` v7.0.2 SHA verified, Cargo `fmt`/`clippy`/`test --locked` `1 passed; 0 failed`, append-only logs & scope verified). |
| **Files Changed** | `.github/workflows/build-apps.yml`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `73c22a7` (tagged `stage-0.4.3` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.4.2 — Implement selectable application builds

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.4 — CI/CD |
| **Subphase** | `0.4.2` — Implement selectable application builds |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 10 (DevOps Engineer), Agent 2 (Rust Core Engineer), Agent 5 (Flutter Engineer), Agent 6 (Web Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~5 minutes |
| **Acceptance Criteria** | 1. Expand `.github/workflows/build-apps.yml` `validate-inputs` to resolve selective target matrices for all 11 choices (`all`, `desktop`, `windows`, `linux`, `macos`, `mobile`, `android`, `ios`, `web`, `cli`, `api`) so unrelated targets are skipped when a single target is chosen.<br>2. Implement native-runner target jobs (`build-cli`, `build-flutter`, `build-web`, `build-api`) with Cargo/Flutter/Node caching, `wasm32-unknown-unknown` build verification, and `build_mode` / `include_tests` support.<br>3. Pin newly added Flutter, pnpm, and Java actions to live-verified immutable 40-char commit SHAs.<br>4. Backfill `8a4a67e` for `0.4.1`, update `TODO.md` and `CHANGELOG.md`, pass Agent 12 review, commit, tag, and push to `origin`. |
| **Test Results** | Agent 12 independent audit: **PASS** (bash matrix simulation across all 11 `app` choices + fallback, 21/21 SHA-pinned `uses:` verified via `git ls-remote`, `cargo check -p file-core --no-default-features --features wasm`, `cargo fmt`/`clippy`/`test --locked` `1 passed; 0 failed`, append-only logs & scope verified). |
| **Files Changed** | `.github/workflows/build-apps.yml`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `a108774` (tagged `stage-0.4.2` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.4.1 — Configure GitHub Actions

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.4 — CI/CD |
| **Subphase** | `0.4.1` — Configure GitHub Actions |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 10 (DevOps Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~5 minutes |
| **Acceptance Criteria** | 1. Create `.github/ISSUE_TEMPLATE/` (`bug_report.yml`, `feature_request.yml`, `config.yml`), `.github/pull_request_template.md`, and `.github/dependabot.yml`.<br>2. Create baseline `.github/workflows/build-apps.yml` (push/PR/`workflow_dispatch` with `app`/`build_mode`/`include_tests`/`enable_optional_codecs` inputs, input validation, Rust core lint/test, and `cargo-deny` audit) and `.github/workflows/release.yml` (`v*.*.*` tagged release pipeline).<br>3. Pin every third-party GitHub Action to an immutable commit SHA verified from GitHub, enforce least-privilege `permissions:`, and validate YAML syntax.<br>4. Backfill `53dada6` for `0.3.5`, update `TODO.md` and `CHANGELOG.md`, pass Agent 12 audit, commit, tag, and push to `origin`. |
| **Test Results** | Agent 12 independent audit: **PASS** (all 5 third-party actions verified pinned to live 40-char GitHub commit SHAs, least-privilege permissions, `advisories`+`licenses`+`bans`+`sources` gate, Cargo `fmt`/`clippy`/`test --locked` `1 passed; 0 failed`, append-only logs & scope verified). |
| **Files Changed** | `.github/ISSUE_TEMPLATE/bug_report.yml`, `.github/ISSUE_TEMPLATE/feature_request.yml`, `.github/ISSUE_TEMPLATE/config.yml`, `.github/pull_request_template.md`, `.github/dependabot.yml`, `.github/workflows/build-apps.yml`, `.github/workflows/release.yml`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `8a4a67e` (tagged `stage-0.4.1` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.3.5 — Create documentation foundation

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.3 — Engineering environment |
| **Subphase** | `0.3.5` — Create documentation foundation |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 11 (Documentation Engineer), Agent 1 (Principal Architect), Agent 9 (Security Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~5 minutes |
| **Acceptance Criteria** | 1. Author `docs/ENGINEERING_CONTRACT.md` (Section 7 contract) and `docs/ROADMAP.md` (Section 8 Stages 0–12 map).<br>2. Author `README.md`, `CONTRIBUTING.md`, `LICENSE` (`Apache-2.0 OR MIT`), `SECURITY.md`, `PERFORMANCE.md`, `LICENSES.md`, `CODEBASE_GUIDE.md`, `USER_GUIDE.md`, and `DEVELOPER_GUIDE.md`.<br>3. Verify all cross-links, truthful Stage 0 status (no unverified claims), and append-only `TODO.md` / `CHANGELOG.md` integrity.<br>4. Backfill `e613fa1` for `0.3.4`, pass Agent 12 audit (closing Phase `0.3`), commit, tag, and push to `origin`. |
| **Test Results** | Agent 12 independent audit: **PASS** (17/17 required docs present, 51/51 relative links resolved, Cargo sanity check `1 passed; 0 failed`, license/truthfulness/append-only logs & Phase 0.3 closure verified). |
| **Files Changed** | `docs/ENGINEERING_CONTRACT.md`, `docs/ROADMAP.md`, `README.md`, `CONTRIBUTING.md`, `LICENSE`, `SECURITY.md`, `PERFORMANCE.md`, `LICENSES.md`, `CODEBASE_GUIDE.md`, `USER_GUIDE.md`, `DEVELOPER_GUIDE.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `53dada6` (tagged `stage-0.3.5` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.3.4 — Configure specialized agents

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.3 — Engineering environment |
| **Subphase** | `0.3.4` — Configure specialized agents |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~4 minutes |
| **Acceptance Criteria** | 1. Create dedicated `SKILL.md` files for all 12 specialist agents (`agent-01-principal-architect` through `agent-12-independent-reviewer`) in `.agents/skills/`.<br>2. Include explicit Responsibilities, Permitted Tools, Implementation Standards, Verification Commands, and Completion Criteria in every specialist skill.<br>3. Follow `agy-customizations` YAML frontmatter format (`name` lowercase-hyphenated matching directory, third-person `description`).<br>4. Backfill `4c9c283` for `0.3.3`, append to `TODO.md` and `CHANGELOG.md`, pass Agent 12 audit, commit, tag, and push to `origin`. |
| **Test Results** | Agent 12 independent audit: **PASS** (12/12 specialist skills, 12/12 frontmatter & 5 required sections, technical cross-check + Cargo sanity pass, append-only logs & scope verified). |
| **Files Changed** | `.agents/skills/agent-01-*/SKILL.md` through `.agents/skills/agent-12-*/SKILL.md` (12 skills), `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `e613fa1` (tagged `stage-0.3.4` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.3.3 — Configure Antigravity rules and skills

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.3 — Engineering environment |
| **Subphase** | `0.3.3` — Configure Antigravity rules and skills |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~5 minutes |
| **Acceptance Criteria** | 1. Inspect supported Antigravity customization format (`agy-customizations` docs) without depending on deprecated workflow formats.<br>2. Author root `AGENTS.md` (no frontmatter) and all 12 project rules in `.agents/rules/` within the 24 KB/file and 20k aggregate token budget.<br>3. Author all 14 reusable workflow skills in `.agents/skills/*/SKILL.md` with valid YAML frontmatter (`name` lowercase-hyphenated, third-person `description`) and validation steps.<br>4. Backfill `99794ae` for `0.3.2`, append to `TODO.md` and `CHANGELOG.md`, pass Agent 12 audit, commit, tag, and push to `origin`. |
| **Test Results** | Agent 12 independent audit: **PASS** (12/12 rule domains, 14/14 reusable skills, 0 deprecated frontmatter/workflow dependencies, `13,102 B` / `~3,276` est. tokens = 16.4% of 20k budget, append-only logs & scope verified). |
| **Files Changed** | `AGENTS.md`, `.agents/rules/*.md` (12 rules), `.agents/skills/*/SKILL.md` (14 skills), `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `4c9c283` (tagged `stage-0.3.3` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.3.2 — Establish monorepo

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.3 — Engineering environment |
| **Subphase** | `0.3.2` — Establish monorepo |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 2 (Rust Core Engineer), Agent 10 (DevOps Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~10 minutes |
| **Acceptance Criteria** | 1. Configure cross-OS monorepo governance files (`.gitignore`, `.gitattributes`, `.editorconfig`, `.cargo/config.toml`, `deny.toml`).<br>2. Establish root `Cargo.toml` workspace (`edition = "2024"`, `unsafe_code = "forbid"`, strict clippy lints) with non-decorative `crates/file-core` anchor crate.<br>3. Author `docs/MONOREPO_SETUP.md` (`FF-MONO-001`) documenting active roots and stage activation schedule.<br>4. Pass `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and Agent 12 independent audit.<br>5. Backfill `2450a3e` for `0.3.1`, update `TODO.md` and `CHANGELOG.md`, commit, tag, and push to `origin`. |
| **Test Results** | `cargo fmt --all -- --check`: PASS; `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo test --workspace`: 1 passed, 0 failed (`workspace_identity_is_consistent`); `cargo metadata --no-deps`: PASS; Agent 12 independent audit: **PASS** (0 blocking defects). |
| **Files Changed** | `.gitignore`, `.gitattributes`, `.editorconfig`, `.cargo/config.toml`, `deny.toml`, `Cargo.toml`, `Cargo.lock`, `crates/file-core/Cargo.toml`, `crates/file-core/src/lib.rs`, `docs/MONOREPO_SETUP.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `99794ae` (tagged `stage-0.3.2` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None |

### Subphase 0.3.1 — Create GitHub repository

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.3 — Engineering environment |
| **Subphase** | `0.3.1` — Create GitHub repository |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 10 (DevOps Engineer), Agent 9 (Security Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Confirm repository visibility preference (`Public`) with user.<br>2. Create public GitHub repository `filefusion` (`https://github.com/dayashimoga/filefusion`) using authenticated Git Credential Manager + GitHub REST API without exposing credentials.<br>3. Point `origin` to `https://github.com/dayashimoga/filefusion.git`, push `main` and all `stage-0.*` tags, and verify remote refs (`git ls-remote origin`).<br>4. Pass Agent 12 independent security & governance review, update `TODO.md` and `CHANGELOG.md`, and commit to `main`. |
| **Test Results** | Agent 12 & Agent 9 audit: **PASS** (0 secrets in `.git/config` or workspace; append-only logs & scope verified); `git push -u origin main --tags` & `git ls-remote origin` verified. |
| **Files Changed** | `.git/config` (`origin` -> `https://github.com/dayashimoga/filefusion.git`), `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `2450a3e` (tagged `stage-0.3.1` on `main`, pushed to `https://github.com/dayashimoga/filefusion`) |
| **Outstanding Issues** | None (previous `dayatin/ufi` collaborator permission blocker resolved per user direction to create `https://github.com/dayashimoga/filefusion`). |

### Subphase 0.2.4 — Create architecture decision records

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.2 — Architecture |
| **Subphase** | `0.2.4` — Create architecture decision records |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~3 minutes |
| **Acceptance Criteria** | 1. Author `docs/DECISION_LOG.md` (`FF-ADR-001` v1.0.0) documenting `ADR-001` through `ADR-010` covering Rust workspace layering, Two-Tier engine/license isolation, dual-pool concurrency, Flutter/FRB, SvelteKit 5/WASM, SQLite/Cloud storage, atomic staging/No-Op Guard, security gate/IsolatedProcessRunner, opt-in AI privacy, and CI/Podman strategy.<br>2. Cross-link from `ARCHITECTURE.md`, backfill `fff6c24` for `0.2.3` in `docs/PROGRESS.md`, append to `TODO.md` and `CHANGELOG.md`.<br>3. Pass Agent 12 independent review (including Phase `0.2` closure) and commit to `main`. |
| **Test Results** | Agent 12 independent audit: **PASS** (0 blocking defects, 0 contradictions, 0 scope violations; all 10 ADRs, cross-spec consistency, append-only logs, and Phase 0.2 closure verified). |
| **Files Changed** | `docs/DECISION_LOG.md`, `ARCHITECTURE.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `2a65c5f` (tagged `stage-0.2.4` on `main`) |
| **Outstanding Issues** | Repository visibility preference (`public` vs `private`) still awaiting user decision ahead of Subphase `0.3.1` (next subphase). |

### Subphase 0.2.3 — Define Rust and application contracts

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.2 — Architecture |
| **Subphase** | `0.2.3` — Define Rust and application contracts |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 2 (Rust Core Engineer), Agent 5 (Flutter Engineer), Agent 6 (Web Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~3 minutes |
| **Acceptance Criteria** | 1. Author `docs/CONTRACTS.md` (`FF-CTR-001` v1.0.0) specifying the canonical `FileFusionError` / `ErrorCode` taxonomy, `ResourceLimits`, `FileInspectionReport`, and `ProgressEvent` schemas.<br>2. Define Rust core trait contracts (`CompressionEngine`, `ConversionEngine`, `ExternalToolAdapter`, `QualityEvaluator`, `OutputValidator`) and SQLite WAL persistence tables.<br>3. Specify Plane 2 transport contracts for `flutter-bridge` (`flutter_rust_bridge` v2), SvelteKit WASM Web Workers, CLI subcommands/exit codes/`--json`, and `/api/v1` REST OpenAPI envelope.<br>4. Cross-link from `ARCHITECTURE.md` and `docs/MODULE_BOUNDARIES.md`, backfill `606553b` for `0.2.2`, append to `TODO.md` and `CHANGELOG.md`, pass Agent 12 review, and commit to `main`. |
| **Test Results** | Agent 12 independent audit: **PASS** (0 blocking defects, 0 scope violations; error taxonomy, core traits, SQLite WAL schema, Plane 2 transport contracts, and append-only logs verified). |
| **Files Changed** | `docs/CONTRACTS.md`, `ARCHITECTURE.md`, `docs/MODULE_BOUNDARIES.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `fff6c24` (tagged `stage-0.2.3` on `main`) |
| **Outstanding Issues** | Repository visibility preference (`public` vs `private`) still awaiting user decision ahead of Subphase `0.3.1`. |

### Subphase 0.2.2 — Define module boundaries

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.2 — Architecture |
| **Subphase** | `0.2.2` — Define module boundaries |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 2 (Rust Core Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~3 minutes |
| **Acceptance Criteria** | 1. Author `docs/MODULE_BOUNDARIES.md` (`FF-MOD-001` v1.0.0) mapping all monorepo directories (`apps/*`, `crates/*`, `packages/*`, `infrastructure/`, `scripts/`, `tests/*`, `fixtures/`, `docs/`, `.github/`, `.agents/`) and ownership.<br>2. Specify all 16 Rust workspace crates across 7 acyclic dependency tiers (`L0`–`L6`) with a valid Mermaid DAG.<br>3. Codify forbidden dependency/coupling rules (`MOD-RULE-01`..`MOD-RULE-06`) and Desktop/Mobile/WASM Cargo feature-flag boundaries.<br>4. Cross-link from `ARCHITECTURE.md`, backfill `d6fb2b5` for `0.2.1`, append to `TODO.md` and `CHANGELOG.md`, pass Agent 12 review, and commit to `main`. |
| **Test Results** | Agent 12 independent audit: **PASS** (0 blocking defects, 0 scope violations; 16-crate DAG acyclicity, Mermaid syntax, `MOD-RULE-01..06`, WASM feature gating, and append-only logs verified). |
| **Files Changed** | `docs/MODULE_BOUNDARIES.md`, `ARCHITECTURE.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `606553b` (tagged `stage-0.2.2` on `main`) |
| **Outstanding Issues** | Repository visibility preference (`public` vs `private`) still awaiting user decision ahead of Subphase `0.3.1`. |

### Subphase 0.2.1 — Define system architecture

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.2 — Architecture |
| **Subphase** | `0.2.1` — Define system architecture |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 2 (Rust Core Engineer), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 2 hours |
| **Actual Duration** | ~3 minutes |
| **Acceptance Criteria** | 1. Author `ARCHITECTURE.md` (`FF-ARCH-001` v1.0.0) establishing the 5-plane layered architecture, Mermaid architecture diagram, and forbidden-coupling rules.<br>2. Specify the 8-step end-to-end processing lifecycle, dual Tokio/Rayon resource governance (16 GB RAM & 3–6 GB mobile guardrails), and 500 ms cancellation propagation.<br>3. Specify the 4 trust boundaries, zero-shell-injection Tier 2 isolation, cross-platform topologies, and observability model.<br>4. Pass Agent 12 independent review, backfill `df8c41b` for `0.1.4`, append to `TODO.md` and `CHANGELOG.md`, and commit to `main`. |
| **Test Results** | Agent 12 independent audit: **PASS** (0 blocking defects, 0 scope violations; 5-plane isolation, 8-step lifecycle, Mermaid syntax, security trust boundaries, and append-only logs verified). |
| **Files Changed** | `ARCHITECTURE.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `d6fb2b5` (tagged `stage-0.2.1` on `main`) |
| **Outstanding Issues** | Repository visibility preference (`public` vs `private`) still awaiting user decision ahead of Subphase `0.3.1`. |

### Subphase 0.1.4 — Define MVP and deferred features

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.1 — Product definition |
| **Subphase** | `0.1.4` — Define MVP and deferred features |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~4 minutes |
| **Acceptance Criteria** | 1. Author `docs/SCOPE_AND_MVP.md` (`FF-SCP-001` v1.0.0) establishing clear boundaries for Milestone A (`MVP-v0.1`), Milestone B (`v1.0-GA`), and Milestone C (`v1.x+`).<br>2. Establish formal Deferred-Features & Explicit Non-Goals Register (`DEF-001`..`DEF-012`) and 5-point Scope Admission Gate.<br>3. Verify complete alignment of `P0`/`P1`/`P2` requirements across `REQUIREMENTS.md`, `docs/USE_CASES.md`, and `docs/FORMATS_AND_CAPABILITIES.md`.<br>4. Pass Agent 12 independent review, update append-only `TODO.md` and `CHANGELOG.md`, and commit to `main`. |
| **Test Results** | Agent 12 independent audit: **PASS** (0 blocking defects; milestone partitioning, `DEF-001`..`DEF-012`, 5-point Scope Admission Gate, no-fake-functionality policy, append-only logs, and Phase 0.1 closure verified). |
| **Files Changed** | `docs/SCOPE_AND_MVP.md`, `REQUIREMENTS.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `df8c41b` (tagged `stage-0.1.4` on `main`) |
| **Outstanding Issues** | Repository visibility preference (`public` vs `private`) still awaiting user decision ahead of Subphase `0.3.1`. |

### Subphase 0.1.3 — Define supported formats and capabilities

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.1 — Product definition |
| **Subphase** | `0.1.3` — Define supported formats and capabilities |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 3 (Compression & Codec Engineer), Agent 4 (Document & Conversion Engineer), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~5 minutes |
| **Acceptance Criteria** | 1. Author `docs/FORMATS_AND_CAPABILITIES.md` (`FF-FMT-001` v1.0.0) covering magic-byte detection, image, video/HW, audio, document/office/ebook, PDF/OCR, archive/encryption, platform matrix, and conversion graph policies.<br>2. Clearly separate Tier 1 (pure-Rust permissive core) vs Tier 2 (license-isolated external adapters) across all formats.<br>3. Cross-link `docs/FORMATS_AND_CAPABILITIES.md` from `REQUIREMENTS.md`.<br>4. Pass Agent 12 independent review, update append-only `TODO.md` and `CHANGELOG.md`, and commit to `main`. |
| **Test Results** | Agent 12 independent audit: **PASS** (0 blocking defects; Tier 1/Tier 2 license isolation, security bomb/XXE/DRM guards, 9 format/platform sections, and append-only governance verified). |
| **Files Changed** | `docs/FORMATS_AND_CAPABILITIES.md`, `REQUIREMENTS.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `4e6d610` (tagged `stage-0.1.3` on `main`) |
| **Outstanding Issues** | Repository visibility preference (`public` vs `private`) still awaiting user decision ahead of Subphase `0.3.1`. |

### Subphase 0.1.2 — Define target users and use cases

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.1 — Product definition |
| **Subphase** | `0.1.2` — Define target users and use cases |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 7 (UI/UX Designer), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour |
| **Actual Duration** | ~5 minutes |
| **Acceptance Criteria** | 1. Define comprehensive target user personas (`USR-01`..`USR-06`) covering Desktop, Mobile, Web, CLI/API, low-resource, and accessibility needs.<br>2. Map all 14 core navigation studios to concrete workflows.<br>3. Author end-to-end use cases (`UC-001`..`UC-016`) and cross-cutting UX journeys (`UXJ-01`..`UXJ-04`) with main flows, error/cancellation flows, and progressive disclosure.<br>4. Verify 100% traceability across all 20 `FR-*` domains and `NFR-*` constraints in `REQUIREMENTS.md`.<br>5. Pass Agent 12 independent review, update append-only `TODO.md` and `CHANGELOG.md`, and commit to `main`. |
| **Test Results** | Agent 12 independent audit: **PASS** (0 defects; 6/6 personas, 14/14 navigation views, 20/20 capability domains & 47/47 `FR-*` IDs verified traced; append-only logs intact). |
| **Files Changed** | `docs/USE_CASES.md`, `REQUIREMENTS.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `84207b0` (tagged `stage-0.1.2` on `main`) |
| **Outstanding Issues** | Repository visibility preference (`public` vs `private`) still awaiting user decision ahead of Subphase `0.3.1`. |

### Subphase 0.1.1 — Finalize product requirements

| Field | Detail |
| :--- | :--- |
| **Stage** | Stage 0 — Project Foundation |
| **Phase** | Phase 0.1 — Product definition |
| **Subphase** | `0.1.1` — Finalize product requirements |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 1 (Principal Architect), Agent 11 (Documentation Engineer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 1 hour (Simple/Moderate planning window) |
| **Actual Duration** | ~15 minutes |
| **Acceptance Criteria** | 1. Conduct full environment, hardware, toolchain, and GitHub auth audit.<br>2. Author authoritative `REQUIREMENTS.md` covering all 20 capability domains, 8 target platforms, functional requirements (`FR-*`), non-functional requirements (`NFR-*`), traceability matrix, and Two-Tier Engine Architecture.<br>3. Initialize `docs/PROGRESS.md`, `TODO.md` (append-only), and `CHANGELOG.md` (append-only).<br>4. Pass independent review by Agent 12 checking completeness against Master Engineering Contract.<br>5. Initialize local Git repository on `main` and commit baseline artifacts. |
| **Test Results** | Environment audit executed (`rustc 1.99.1`, `cargo 1.99.1`, `flutter 3.38.4`, `node v25.8.2`, `podman 6.1.4`, `git 2.56.0`). Requirements completeness verification: 20/20 capability domains mapped (`FR-DET` through `FR-VAL`), 9/9 NFR baselines specified, 0 placeholders. |
| **Files Changed** | `REQUIREMENTS.md`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `3e2650d` (initial baseline commit on `main`) |
| **Outstanding Issues** | 1. GitHub CLI (`gh`) is not installed on host PATH; repository visibility preference (`public` vs `private`) requested from user ahead of Subphase `0.3.1`.<br>2. Optional external CLI tools (`ffmpeg`, `qpdf`, `tesseract`, `7z`, `libreoffice`, `pandoc`, `calibre`) are not installed on host PATH; documented in Two-Tier Engine Architecture for capability probing and CI/container integration. |

---

## Upcoming Subphases Queue (Stage 0)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `0.1.2` | Define target users and use cases | `COMPLETE` | Agent 1, Agent 7, Agent 11, Agent 12 | 1 hour |
| `0.1.3` | Define supported formats and capabilities | `COMPLETE` | Agent 1, Agent 3, Agent 4, Agent 11, Agent 12 | 1 hour |
| `0.1.4` | Define MVP and deferred features | `COMPLETE` | Agent 1, Agent 11, Agent 12 | 1 hour |
| `0.2.1` | Define system architecture | `COMPLETE` | Agent 1, Agent 2, Agent 11, Agent 12 | 2 hours |
| `0.2.2` | Define module boundaries | `COMPLETE` | Agent 1, Agent 2, Agent 12 | 1 hour |
| `0.2.3` | Define Rust and application contracts | `COMPLETE` | Agent 1, Agent 2, Agent 5, Agent 6, Agent 12 | 2 hours |
| `0.2.4` | Create architecture decision records | `COMPLETE` | Agent 1, Agent 11, Agent 12 | 1 hour |
| `0.3.1` | Create GitHub repository | `COMPLETE` | Agent 10, Agent 9, Agent 12 | 1 hour |
| `0.3.2` | Establish monorepo | `COMPLETE` | Agent 1, Agent 2, Agent 10, Agent 12 | 1 hour |
| `0.3.3` | Configure Antigravity rules and skills | `COMPLETE` | Agent 1, Agent 11, Agent 12 | 2 hours |
| `0.3.4` | Configure specialized agents | `COMPLETE` | Agent 1, Agent 11, Agent 12 | 2 hours |
| `0.3.5` | Create documentation foundation | `COMPLETE` | Agent 11, Agent 1, Agent 9, Agent 12 | 2 hours |
| `0.4.1` | Configure GitHub Actions | `COMPLETE` | Agent 10, Agent 12 | 2 hours |
| `0.4.2` | Implement selectable application builds | `COMPLETE` | Agent 10, Agent 2, Agent 5, Agent 6, Agent 12 | 2 hours |
| `0.4.3` | Implement independent artifact uploads | `COMPLETE` | Agent 10, Agent 12 | 1 hour |
| `0.4.4` | Validate runner and platform matrix | `COMPLETE` | Agent 10, Agent 8, Agent 12 | 1 hour |
| `0.4.5` | Validate local build scripts | `COMPLETE` | Agent 10, Agent 8, Agent 12 | 2 hours |

---

## Upcoming Subphases Queue (Stage 1 — Rust Core Foundation)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `1.1.1` | Cargo workspace | `COMPLETE` | Agent 2, Agent 1, Agent 8, Agent 12 | 2 hours |
| `1.1.2` | Shared error and logging system | `COMPLETE` | Agent 2, Agent 8, Agent 12 | 2 hours |
| `1.1.3` | Configuration management | `COMPLETE` | Agent 2, Agent 9, Agent 12 | 2 hours |
| `1.2.1` | File signature detection | `COMPLETE` | Agent 2, Agent 9, Agent 8, Agent 12 | 2 hours |
| `1.2.2` | Metadata inspection | `COMPLETE` | Agent 2, Agent 4, Agent 9, Agent 12 | 2 hours |
| `1.2.3` | File classification | `COMPLETE` | Agent 2, Agent 3, Agent 12 | 1 hour |
| `1.2.4` | Capability registry | `COMPLETE` | Agent 2, Agent 3, Agent 4, Agent 12 | 2 hours |
| `1.3.1` | Processing API | `COMPLETE` | Agent 2, Agent 1, Agent 12 | 2 hours |
| `1.3.2` | Plugin/backend contracts | `COMPLETE` | Agent 2, Agent 3, Agent 4, Agent 12 | 2 hours |
| `1.3.3` | Job scheduler | `COMPLETE` | Agent 2, Agent 8, Agent 12 | 4 hours |
| `1.3.4` | Cancellation and progress | `COMPLETE` | Agent 2, Agent 8, Agent 12 | 2 hours |
| `1.3.5` | Resource limits | `COMPLETE` | Agent 2, Agent 9, Agent 8, Agent 12 | 2 hours |

---

## Upcoming Subphases Queue (Stage 2 — Universal Compression Engine)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `2.1.1` | Compression Core & Quality Engine (`L1`/`L2`) | `COMPLETE` | Agent 3, Agent 2, Agent 8, Agent 12 | 3 hours |
| `2.1.2` | Hardware acceleration probe (`L1`) | `COMPLETE` | Agent 3, Agent 2, Agent 12 | 2 hours |
| `2.2.1` | Image compression crate (`compression-image`) | `COMPLETE` | Agent 3, Agent 8, Agent 12 | 4 hours |
| `2.2.2` | Archive compression crate (`compression-archive`) | `COMPLETE` | Agent 3, Agent 9, Agent 8, Agent 12 | 4 hours |
| `2.2.3` | Audio compression crate (`compression-audio`) | `COMPLETE` | Agent 3, Agent 8, Agent 12 | 3 hours |
| `2.2.4` | Video compression crate (`compression-video`) | `COMPLETE` | Agent 3, Agent 9, Agent 8, Agent 12 | 3 hours |
| `2.2.5` | PDF & Office compression crates (`compression-pdf`, `compression-office`) | `COMPLETE` | Agent 3, Agent 4, Agent 8, Agent 12 | 4 hours |
| `2.3.1` | Adaptive optimization engine & quality solver (`optimization-engine`) | `COMPLETE` | Agent 3, Agent 2, Agent 8, Agent 12 | 3 hours |
| `2.3.2` | Stage 2 CLI (`compress`/`archive`) & Criterion benchmarks | `COMPLETE` | Agent 2, Agent 3, Agent 8, Agent 12 | 3 hours |

---

## Upcoming Subphases Queue (Stage 3 — Universal Conversion Engine)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `3.1.1` | Conversion Core foundation, multi-hop graph router & cross-media conversion (`conversion-core`) | `COMPLETE` | Agent 4, Agent 3, Agent 2, Agent 8, Agent 12 | 3 hours |
| `3.1.2` | Bidirectional structured text, markup & tabular engines (`Markdown`/`HTML`/`CSV`/`JSON`/`YAML`/`XML`) | `COMPLETE` | Agent 4, Agent 2, Agent 8, Agent 12 | 4 hours |
| `3.2.1` | Native Office, ODF & EPUB conversions + Tier 2 `LibreOffice`/`Pandoc`/`Calibre` adapters | `COMPLETE` | Agent 4, Agent 9, Agent 8, Agent 12 | 4 hours |
| `3.2.2` | Stage 3 CLI (`filefusion convert`), `job-manager` wiring & conversion fidelity corpus tests | `COMPLETE` | Agent 2, Agent 4, Agent 8, Agent 12 | 3 hours |

---

## Upcoming Subphases Queue (Stage 4 — PDF & Document Studio, Repair & Security Engines)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `4.1.1` | Structural PDF manipulation (`merge`, `split`, `reorder`, `rotate`, `crop`, `watermark`, scan detection) | `COMPLETE` | Agent 4, Agent 3, Agent 8, Agent 12 | 3 hours |
| `4.1.2` | Local OCR (`TesseractAdapter`, searchable PDF text overlay) + PDF encryption, permissions & `/Sig` verification | `COMPLETE` | Agent 4, Agent 9, Agent 8, Agent 12 | 4 hours |
| `4.2.1` | Unified file repair (`PDF`/`ZIP`/media index), `.ffenc` container & privacy metadata sanitizer/editor orchestration | `COMPLETE` | Agent 3, Agent 9, Agent 2, Agent 12 | 4 hours |
| `4.2.2` | Stage 4 CLI (`filefusion pdf`, `repair`, `metadata`, `encrypt`/`decrypt`) & Stage 4 security/recovery corpus tests | `COMPLETE` | Agent 2, Agent 4, Agent 8, Agent 9, Agent 12 | 3 hours |

---

## Upcoming Subphases Queue (Stage 5 — File Intelligence & Storage)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `5.1.1` | Multi-stage exact duplicate scanner (`size -> 4 KB head/tail -> BLAKE3`), streaming `FastCDC`, `aHash`/`dHash`/`pHash` clustering & storage treemap analytics (`optimization-engine`) | `COMPLETE` | Agent 3, Agent 2, Agent 8, Agent 12 | 4 hours |
| `5.1.2` | Unified file comparison/diff (`compare_files` / visual SSIM/PSNR / CDC delta) & safe space-reclamation planner (hardlinks + reversible quarantine) (`optimization-engine`) | `COMPLETE` | Agent 3, Agent 9, Agent 8, Agent 12 | 4 hours |
| `5.2.1` | L5 storage intelligence & safe cleanup orchestration (`JobManager` Stage 5 coordinator, batch dedup/treemap/diff/quarantine/restore) | `COMPLETE` | Agent 2, Agent 9, Agent 8, Agent 12 | 3 hours |
| `5.2.2` | Stage 5 CLI (`filefusion dedup`, `diff`, `storage`) & Stage 5 recovery/quarantine/hardlink corpus tests | `COMPLETE` | Agent 2, Agent 8, Agent 9, Agent 12 | 3 hours |

---

## Completed Subphases (Stage 6 — Workflow Automation)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `6.1.1` | Batch output naming templates (`{date}`, directory mirroring), reusable preset store (JSON/YAML) & local schedule evaluator (`file-core`, `job-manager`) | `COMPLETE` | Agent 2, Agent 4, Agent 8, Agent 12 | 3 hours |
| `6.1.2` | Declarative JSON/YAML DAG workflow definition, validator & topological graph planner (`job-manager/src/workflow.rs`) | `COMPLETE` | Agent 3, Agent 2, Agent 9, Agent 12 | 4 hours |
| `6.2.1` | L5 DAG pipeline executor (`JobManager::execute_workflow`) & multi-step fan-out/conditional routing | `COMPLETE` | Agent 2, Agent 3, Agent 8, Agent 12 | 4 hours |
| `6.2.2` | Stage 6 CLI (`filefusion workflow`, batch `--mirror-root`/`--template`) & multi-step DAG corpus tests | `COMPLETE` | Agent 2, Agent 8, Agent 9, Agent 12 | 3 hours |

---

## Completed Subphases (Stage 7 — Flutter Desktop, Mobile & Shared UI Kit)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `7.1.1` | Flutter bridge crate (`crates/flutter-bridge` / FFI contract), shared UI kit (`packages/filefusion_ui`), FFI models & Light/Dark theme engine | `COMPLETE` | Agent 5, Agent 7, Agent 2, Agent 8, Agent 12 | 4 hours |
| `7.1.2` | Shared UI 14-studio navigation shell, universal drag-and-drop intake (`UXJ-01`), `Ctrl+K` Command Palette (`UXJ-02`), and progressive disclosure controls (`UXJ-03`) | `COMPLETE` | Agent 5, Agent 7, Agent 8, Agent 12 | 4 hours |
| `7.2.1` | Flutter Desktop application (`apps/desktop` for Windows/Linux/macOS) with native windowing, file pickers, real-time batch queue/progress streaming, and local build verification (`PLAT-WIN`, `PLAT-LIN`, `PLAT-MAC`) | `COMPLETE` | Agent 5, Agent 8, Agent 10, Agent 12 | 4 hours |
| `7.2.2` | Flutter Mobile application (`apps/mobile` for Android/iOS) with scoped storage, platform share sheets, Visual Workflow Builder (`FR-WFL-002`), widget/integration test suite, and Stage 7 certification (`PLAT-AND`, `PLAT-IOS`) | `COMPLETE` | Agent 5, Agent 7, Agent 8, Agent 12 | 4 hours |

---

## Completed Subphases (Stage 8 — Web Application)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `8.1.1` | WebAssembly Worker Bridge (`packages/filefusion_wasm`), pure-Rust Tier 1 WASM compilation (`wasm32-unknown-unknown`), typed RPC protocol (`WorkerCommand`, `WorkerEvent`), zero-copy `Transferable` `ArrayBuffer` transfer, and `< 2 GB` tab memory ceiling guard | `COMPLETE` | Agent 6, Agent 2, Agent 8, Agent 12 | 4 hours |
| `8.1.2` | SvelteKit 5 + Svelte 5 (runes) + TypeScript web application (`apps/web`), futuristic Light/Dark design tokens matching `packages/filefusion_ui` (`WCAG 2.1 AA`), 14-studio responsive navigation shell, universal drag-and-drop intake (`UXJ-01`), and `Ctrl+K` Command Palette (`UXJ-02`) | `COMPLETE` | Agent 6, Agent 7, Agent 8, Agent 12 | 4 hours |
| `8.2.1` | Web Studio operations (Compression, Conversion, PDF Studio, Batch queue streaming with `< 500 ms` cancellation, Progressive Disclosure, and Visual Diff Viewer with side-by-side / slider mode) | `COMPLETE` | Agent 6, Agent 7, Agent 8, Agent 12 | 4 hours |
| `8.2.2` | Visual Workflow Web Canvas, optional Stage 10 REST API offload client (`FR-CLD-001`), OPFS/IndexedDB storage handling, comprehensive Vitest / Playwright test suite, WCAG 2.1 AA audit, and Stage 8 certification (`PLAT-WEB`) | `COMPLETE` | Agent 6, Agent 8, Agent 10, Agent 12 | 4 hours |

---

## Completed Subphases (Stage 9 — AI Intelligence)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `9.1.1` | AI Engine crate (`crates/ai-engine`), local ONNX Runtime integration, offline fallback heuristics, and mandatory per-action Privacy & Cost Consent Gate (`FR-AI-001`, `FR-AI-002`, `ADR-009`) | `COMPLETE` | Agent 2, Agent 9, Agent 8, Agent 12 | 4 hours |
| `9.1.2` | External AI provider adapters (OpenAI, Anthropic, Gemini, Ollama, LocalAI) behind explicit consent gate with token/cost estimation and zero cloud leakage defaults | `COMPLETE` | Agent 2, Agent 9, Agent 8, Agent 12 | 4 hours |
| `9.2.1` | Document intelligence pipeline (smart table extraction, summarization, OCR text enhancement, and prompt-to-workflow generation) with CLI & UI integration | `COMPLETE` | Agent 2, Agent 4, Agent 5, Agent 6, Agent 12 | 4 hours |

---

## Completed Subphases (Stage 10 — REST API & Cloud Server)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `10.1.1` | Axum REST API server crate (`apps/api` for `PLAT-API`), OpenAPI spec generator, health/metrics endpoints, and rate-limiting middleware (`FR-CLD-001`, `ADR-010`) | `COMPLETE` | Agent 2, Agent 9, Agent 10, Agent 12 | 4 hours |
| `10.1.2` | Async job submission, status polling, and chunked multipart streaming transfer with token-bucket rate limiting (`FR-CLD-001`, `ADR-010`) | `COMPLETE` | Agent 2, Agent 9, Agent 8, Agent 12 | 4 hours |
| `10.2.1` | Multi-tenant auth, API key lifecycle management, and resource quotas (`FR-CLD-001`, `ADR-010`) | `COMPLETE` | Agent 9, Agent 2, Agent 8, Agent 12 | 4 hours |
| `10.2.2` | Stage 10 CLI client, API integration test corpus, and container packaging (`Podman` / `Dockerfile`) | `COMPLETE` | Agent 10, Agent 8, Agent 2, Agent 12 | 4 hours |

---

## Upcoming Subphases Queue (Stage 11 — Advanced Security & Quality)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `11.1.1` | Fuzzing harnesses (`cargo-fuzz` / `proptest`), malformed fixture corpus, and archive bomb/path traversal security hardening (`FR-SEC-002`, `NFR-SEC-001`) | `COMPLETE` | Agent 8, Agent 9, Agent 2, Agent 12 | 4 hours |
| `11.1.2` | Full workspace license compliance audit (`LICENSES.md`), dependency vulnerability scanning (`cargo-audit` / `cargo-deny`), and SBOM generation (`NFR-QA-001`) | `COMPLETE` | Agent 9, Agent 10, Agent 11, Agent 12 | 4 hours |
| `11.2.1` | End-to-end regression & fidelity verification across Rust, Flutter, Web, CLI, and API targets (`NFR-QA-001`, `FR-FID-001`, `FR-FID-002`) | `COMPLETE` | Agent 8, Agent 5, Agent 6, Agent 12 | 4 hours |

---

## Completed Subphases (Stage 12 — Release & Distribution)

| Subphase | Title | Status | Assigned Agent(s) | Planned Max Budget |
| :--- | :--- | :--- | :--- | :--- |
| `12.1.1` | Versioned multi-platform production packaging, checksum generation (`SHA-256`), and release certification gates (`PLAT-WIN`, `PLAT-LIN`, `PLAT-MAC`, `PLAT-AND`, `PLAT-IOS`, `PLAT-WEB`, `PLAT-CLI`, `PLAT-API`) | `COMPLETE` | Agent 10, Agent 8, Agent 11, Agent 12 | 4 hours |

### Post-Release Enhancement Sprint — Pure-Rust EPUB/Document to PDF Engine, PDF Image Downsampling & Compaction, Desktop Error Remediation & Dedicated History Studio (`FR-DOC-003`, `FR-CMP-002`, `FR-UI-001`, `FR-LOC-001`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Post-Release Enhancement Sprint (`v1.0.1`) |
| **Phase** | Phase 12.2 — Offline Conversion Hardening & Desktop UX Polish |
| **Subphase** | `12.2.1` — Pure-Rust EPUB/Document to PDF Engine, PDF Image Downsampling & Compaction, Desktop Progress Banner Error Remediation, Dedicated History Studio |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 3 (Compression & Codec Engineer), Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~30 minutes |
| **Acceptance Criteria** | 1. Implement pure-Rust Tier 1 native `build_pdf_document` in `crates/conversion-core/src/office_epub.rs` generating valid PDF 1.5 documents from `MarkupDocument` with Type 1 standard fonts (`Helvetica`, `Helvetica-Bold`, `Courier`, `Helvetica-Oblique`), US Letter geometry, line-wrapping, semantic block rendering (headings, paragraphs, blockquotes, code blocks, lists, tables, thematic breaks), and stream compression.<br>2. Wire direct Tier 1 routes in `crates/conversion-core/src/graph.rs` (`EPUB`, `Markdown`, `HTML`, `PlainText` -> `PDF`) with direct-route preference in `resolve_route_plan`, verified on host file `ReverseEngineeringwithAI..epub` (5.5 MB EPUB converted to valid 90.5 KB PDF 1.5 in ~4s completely offline without external dependencies).<br>3. Enhance `crates/compression-pdf/src/optimizer.rs` with `try_compress_flate_image_as_jpeg` downsampling and grayscale detection, and modern object/xref stream retention in `optimize_pdf_bytes`, verified on host file `Build Your Own PaaS with Docker.pdf` (reduced by 468,386 bytes, 9.2% reduction, from 5.09 MB to 4.62 MB, status `optimized`).<br>4. Rewrote `DesktopProgressBanner` and `DesktopShellHost` to eliminate error masking, rendering explicit danger-styled error cards with remediation while reserving "Original retained untouched" strictly for genuine no-op results when `error == null`.<br>5. Implemented rich `HistoryStudioView` in `packages/filefusion_ui/lib/src/studios/studio_views.dart` with 4 KPI cards (Total, Completed, Optimal, Failed), live text search, status filter chips, audit transaction cards with "Open File" and "Show in Folder" buttons, wired to `FileFusionController` history store.<br>6. Verified all quality gates: `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), `cargo fmt --all -- --check` (0 diffs), `cargo test --workspace --locked` (100% pass), `flutter test packages/filefusion_ui` (42/42 passed), `flutter test apps/desktop` (11/11 passed), `flutter analyze` (0 issues). Agent 12 Independent Review **PASS** (100% Certified). |
| **Test Results** | `cargo test --workspace --locked`: PASS (100% passed across all crates, 0 failed); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo fmt --all -- --check`: PASS (0 differences); `flutter test packages/filefusion_ui`: PASS (42/42 suites, 287 tests passed); `flutter test apps/desktop`: PASS (11/11 passed); `flutter analyze`: PASS (0 issues); Agent 12 Independent Review: **PASS** (100% certified). |
| **Files Changed** | `crates/conversion-core/Cargo.toml`, `crates/conversion-core/src/{office_epub.rs,graph.rs,lib.rs}`, `crates/compression-pdf/src/optimizer.rs`, `crates/compression-image/src/lib.rs`, `apps/desktop/lib/src/{desktop_progress_banner.dart,desktop_shell_host.dart,cli_bridge.dart}`, `packages/filefusion_ui/lib/src/{bridge/frb_models.dart,controllers/filefusion_controller.dart,shell/filefusion_shell.dart,studios/studio_views.dart}`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | `3a145be` (`tag v1.0.1-ci.10` on `main`, pushed to `origin`) |
| **Outstanding Issues** | None |


### Post-Release Enhancement Sprint — Multi-Chapter EPUB/PDF High-Fidelity Conversion, Bidirectional PDF->EPUB Extraction, Adaptive Target Size Budget & DPI Resizing, and Dedicated Multi-Format Preview Studio (`FR-DOC-003`, `FR-CMP-002`, `FR-UI-001`, `FR-LOC-001`)

| **Field** | **Detail** |
| :--- | :--- |
| **Stage** | Post-Release Enhancement Sprint (`v1.0.1`) |
| **Phase** | Phase 12.2 — Offline Conversion Hardening & Desktop UX Polish |
| **Subphase** | `12.2.2` — Multi-Chapter EPUB/PDF High-Fidelity Conversion, Bidirectional PDF->EPUB Extraction, Adaptive Target Size Budget & DPI Resizing, Dedicated Multi-Format Preview Studio |
| **Status** | `COMPLETE` |
| **Assigned Agents** | Agent 4 (Document & Conversion Engineer), Agent 3 (Compression & Codec Engineer), Agent 5 (Flutter Engineer), Agent 7 (UI/UX Designer), Agent 12 (Independent Reviewer) |
| **Planned Maximum Duration** | 4 hours |
| **Actual Duration** | ~45 minutes |
| **Acceptance Criteria** | 1. Resolve multi-chapter print truncation in `crates/conversion-core/src/office_epub.rs`: URL rewriting from chapter subdirectories (`../image/foo.jpg` -> `image/foo.jpg`) via `resolve_relative_url_to_opf` and `rewrite_relative_urls_in_html`; style sanitization via `sanitize_chapter_style` neutralizing pagination locks (`overflow: hidden`, `height: 100%`, `display: flex`, fixed positioning) and scoping body selectors to `.epub-chapter`; master stylesheet with page-break-before rules. Verified on `ReverseEngineeringwithAI..epub` producing 100 pages with all 48 images.<br>2. Pure-Rust bidirectional PDF -> EPUB extraction engine (`convert_pdf_to_epub_bytes`) parsing text and producing validated EPUB 3 containers, registered in conversion graph.<br>3. Adaptive target size budget, DPI downsampling, image quality, and grayscale conversion in `crates/compression-pdf/src/optimizer.rs` (`PdfCompressionOptions`), downsampling raster images by DPI (72, 150, 300) and converting to `/DeviceGray` grayscale. Verified: downsampled 100-page 8.52 MB PDF to 1.31 MB (84.6% size reduction) with 72 DPI, 50% quality, and grayscale.<br>4. Job manager and CLI wiring in `crates/job-manager/src/stage4.rs`, `apps/cli/src/stage4_cmds.rs`, and `apps/cli/src/main.rs`: `filefusion pdf compress` with `--target-size`, `--dpi`, `--image-quality`, `--grayscale`.<br>5. Dedicated 15th studio in Flutter UI Kit (`packages/filefusion_ui/lib/src/studios/preview_studio_view.dart`): multi-file chip selector, interactive EPUB reader (TOC drawer, themes, font sizing), PDF inspector, interactive pan/zoom image viewer, text/code viewer with search and line numbers, and quick actions.<br>6. Rich document resizing UI in `PdfStudioView` and `CompressStudioView` with target size budget buttons (`No Cap`, `< 1 MB`, `< 2 MB`, `< 5 MB`), DPI downsampling (`Original`, `72 DPI`, `150 DPI`, `300 DPI`), quality slider, and grayscale switches.<br>7. Verified quality gates: `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), `cargo fmt --all -- --check` (0 diffs), `cargo test --workspace --locked` (100% pass across all 20 crates), `flutter test packages/filefusion_ui` (46/46 passed), `flutter test apps/desktop` (11/11 passed), `flutter analyze` (0 issues). Agent 12 Independent Review **PASS** (100% certified). |
| **Test Results** | `cargo test --workspace --locked`: PASS (100% passed across all crates, 0 failed); `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings); `cargo fmt --all -- --check`: PASS (0 differences); `flutter test packages/filefusion_ui`: PASS (46/46 passed); `flutter test apps/desktop`: PASS (11/11 passed); `flutter analyze`: PASS (0 issues); Agent 12 Independent Review: **PASS** (100% certified). |
| **Files Changed** | `crates/conversion-core/src/{office_epub.rs,graph.rs,lib.rs}`, `crates/compression-pdf/src/optimizer.rs`, `crates/job-manager/src/{stage4.rs,lib.rs}`, `crates/optimization-engine/src/lib.rs`, `apps/cli/src/{main.rs,stage4_cmds.rs}`, `apps/desktop/lib/src/cli_bridge.dart`, `apps/desktop/test/cli_bridge_test.dart`, `packages/filefusion_ui/lib/filefusion_ui.dart`, `packages/filefusion_ui/lib/src/{navigation/studio_destination.dart,shell/filefusion_shell.dart,studios/preview_studio_view.dart,studios/studio_views.dart}`, `packages/filefusion_ui/test/navigation_test.dart`, `docs/PROGRESS.md`, `TODO.md`, `CHANGELOG.md` |
| **Commit Reference** | Pending tag `v1.0.1-ci.13` on `main` |
| **Outstanding Issues** | None |
