# FileFusion `v1.2.0` — Live-Wired Architecture & Release Walkthrough

**Release:** `v1.2.0` (Stage 20 Complete — Live UI Wiring, Document Suite, Scanner & Batch Completion)  
**Baseline:** `v1.1.0` (`c877d20`) → `v1.2.0` (Stages 13–20 across 20 Rust crates, Flutter UI/Desktop/Mobile, Web WASM/SvelteKit 5, CLI, REST API)  
**Privacy & Safety:** 100% offline-first, zero-upload default, `#![forbid(unsafe_code)]`, strict 7-tier acyclic DAG (`L0–L6`), zero `.unwrap()` / `.expect()` / `panic!()` in non-test Rust paths.

---

## 1. What Changed in `v1.2.0` (Stage 20 Summary)

| Phase / Subphase | Deliverable | Key Paths |
| :--- | :--- | :--- |
| **`20.1.1` — Live Router Audit & `v1.2.0` Sync** | Eliminated stale `v0.1.0 WASM` preview artifacts, synced 7 Core Workspaces (`Home`, `Transform`, `PDF & Restore`, `Media Studio`, `Preview`, `Workflows & Vault`, `Activity`) + pinned Settings gear, mounted `GlobalIntakeDock`, added `favicon.svg`, fixed `PdfStudio` missing `initialFiles`. | `apps/web/src/routes/+page.svelte`, `StudioRail.svelte`, `apps/web/static/favicon.svg` |
| **`20.1.2` — Live UI-Route Smoke Gate** | Automated Vitest static route + emitted-bundle smoke suite asserting all 7 workspaces + Settings mount, zero stale `v0.1.0`/`v1.0` tags, and live feature markers emitted in `apps/web/build/`. | `apps/web/tests/routes.smoke.spec.ts` |
| **`20.2.1` — Universal Document Reader (`Preview`)** | Upgraded Reader with PDF clickable thumbnail rail / zoom (`60%–180%`) / `Ctrl+F` search, EPUB chapter TOC / Dark-Sepia-Light themes / font scale, Word (`DOCX`/`ODT`) ZIP-XML headings & tables, Markdown/Notes (`.md`/`.txt`/`.rtf`) split-view quick edit, and Image zoom. | `PreviewStudio.svelte`, `preview_ops.ts` |
| **`20.2.2` — Bidirectional Document Converter** | Built local `PDF ↔ EPUB / DOCX / ODT / Markdown / HTML / TXT` conversion with `--page-range`, fidelity pre-flight warnings, 100+ page REST offload notice, and CLI parity; mounted live inside **PDF & Restore → Convert Document** and **Transform → Convert**. | `doc_convert.ts`, `DocumentConvertPanel.svelte`, `PdfStudio.svelte`, `ConvertStudio.svelte` |
| **`20.3.1` — 2D Perspective, Curve & Clarity Engine** | Upgraded `ai-engine::restoration` with 4-point boundary detection (`detect_document_quad`), 8×8 Gaussian-elimination 2D homography (`solve_homography_3x3` + `warp_perspective_quad`), curved-baseline & per-region tilt rectification, and 4 adaptive clarity modes (`DocumentText`, `Balanced`, `PhotoPreserve`, `DiagramContrast`). Exposed across `ai-engine`, `filefusion ai scan-rectify`, `flutter-bridge`, and `packages/filefusion_wasm` (Rust + TS Web Worker). | `crates/ai-engine/src/restoration.rs`, `apps/cli/src/stage9_cmds.rs`, `crates/flutter-bridge/src/api.rs`, `packages/filefusion_wasm/src/` |
| **`20.3.2` — Intelligent Document Scanner UI** | Built interactive Scanner inside **PDF & Restore → Document Scanner**: batch upload + thumbnail strip, live `getUserMedia` camera capture (with honest fallback), draggable SVG 4-corner perspective handles, worker auto-detect/manual warp, clarity selector, `<SplitCurtainDiff />` compare, and 1-click PDF/A, DOCX, PNG, or batch ZIP export. Added Flutter parity toggles in `RestoreWorkbenchCard`. | `DocumentScannerPanel.svelte`, `scanner_ops.ts`, `restore_workbench_card.dart` |
| **`20.4.1` — Upgraded Image Studio** | Added `-15°..+15°` perspective straighten, exposure (`EV`), contrast, saturation, and 3×3 unsharp-mask sharpen sliders with live preview & real pixel baking into exported buffers alongside crop, rotate/flip, blur/pixelate redaction, AVIF/WebP/PNG/JPEG export, and `<SplitCurtainDiff />` SSIM/PSNR badges. | `ImageStudio.svelte`, `image_ops.ts` |
| **`20.4.2` — Audio & Video Studios Runtime Probe** | Added `probeBrowserMediaCapabilities()` honestly displaying `WebCodecs` / `WebAudio` / `CLI` readiness badges across Audio (waveform, trim/fades, 10-band EQ, adaptive gate + ONNX probe, LUFS) and Video (scrubber, multi-segment cut/merge, crop/scale, SRT burn-in, GIF/WebP export) studios. | `media_ops.ts`, `AudioStudio.svelte`, `VideoStudio.svelte` |
| **`20.5.1` — Concurrent Multi-File Batch Runner** | Upgraded `batchQueue` to bounded concurrent execution (`maxConcurrency = 2`) with per-job `AbortController`, real `BatchExecutor` hooks (real `outputBuffer`/`outputMime`/`outputFileName`/`etaMs`/`throughputMbPerSec`), and wired `Add to Batch Queue` / `Run Batch` across all studios. | `batch_queue.svelte.ts`, `ConvertStudio.svelte`, `DocumentConvertPanel.svelte`, `DocumentScannerPanel.svelte`, `AudioStudio.svelte`, `VideoStudio.svelte` |
| **`20.5.2` — Activity (Jobs & Progress) Screen** | Added reactive active-job badge on the **Activity** rail icon, per-job `cancelJob(id)`, live ETA & `MB/s` throughput, bulk **Retry Failed**, 1-click **Open in Preview**, and real **Download All as ZIP** (`packStoredBinaryZip`). | `StudioRail.svelte`, `JobsActivityStudio.svelte` |
| **`20.5.3` — Version Coherence & Full-Stack Certification** | Synchronized `Cargo.toml`, `packages/filefusion_wasm/package.json`, `apps/web/package.json`, `packages/filefusion_ui/pubspec.yaml`, SBOM generators, and release certification tests to **`1.2.0`**; formatted 3 `apps/mobile` files to match CI `--line-length=120`; ran full Rust, WASM, Web, and Flutter verification gates. | `Cargo.toml`, `Cargo.lock`, `license_guard.rs`, `stage11_cmds.rs`, `release_certification_smoke.rs`, `packages/filefusion_wasm/package.json`, `packages/filefusion_ui/pubspec.yaml` |

---

## 2. Live Workspace Architecture (7 Core Workspaces)

1. **Home** — Universal dropzone, format intelligence, quick routing into every studio.
2. **Transform** — `Convert` (`Markup & Data` + `Convert Document: PDF ↔ EPUB/DOCX/ODT/MD/HTML/TXT`) and `Compress`.
3. **PDF & Restore** — `Compress & DPI`, `Convert Document`, `Document Scanner` (4-corner homography + camera), `Restore Scan` (Sauvola + layout overlays), `Reorder Pages`, `Merge`, `Split`, `Rotate`, `True Redact`, `Annotations`, `Protect`.
4. **Media Studio** — `Image Studio` (crop/rotate/straighten/color/sharpen/redaction/AVIF/diff), `Video Studio` (scrubber/segments/crop/scale/SRT/GIF), `Audio Studio` (waveform/trim/fades/10-band EQ/denoise/LUFS).
5. **Preview** — Integrated offline Reader for PDF, EPUB, DOCX/ODT, Markdown/Notes (split-edit), and Images.
6. **Workflows & Vault** — Visual DAG recipe library, Archive/Repair (`ZIP`/`TAR`/`.ffenc` `AES-256-GCM`), Intelligence & Privacy Vault.
7. **Activity** — Live concurrent batch queue monitor (rail badge count, Active/Paused/Completed/Failed tabs, ETA, `MB/s`, Pause/Resume/Cancel/Retry Failed, Open in Preview, Download All as ZIP, OPFS artifacts).
- **Pinned Footer:** Offline Core status pill + **Settings** gear (threads, RAM budget, hardware acceleration, local-only mode, `runDoctor()` diagnostics, offline license tiers).

---

## 3. Running & Verifying Locally

```powershell
# Preview the freshly built v1.2.0 Web Studio SPA
pnpm --dir apps/web build
pnpm --dir apps/web preview --port 4173 --host 127.0.0.1
# Open http://127.0.0.1:4173/ (press Ctrl+Shift+R to bypass stale browser cache)

# Run automated Live UI-Route & Bundle Smoke Test
pnpm --dir apps/web smoke:routes

# Run the native CLI 2D document scanner
cargo run -p filefusion-cli -- ai scan-rectify scan.pgm -o rectified.pgm --clarity document-text --json
```

---

## 4. Honest Platform & Dependency Constraints

- **Pure-Rust / Zero Unapproved Deps:** Optional native libraries not in `Cargo.lock` (`rusqlite`, `ed25519-dalek`, `ort`, `vtracer`, `hayro`, `ffmpeg`) stay decoupled behind honest local capability probes and deterministic pure-Rust fallbacks (`*.wal.jsonl` WAL queue, `homography-2d`, Sauvola illumination removal, scanline SVG vectorizer, 2× bilinear upscale).
- **Browser Runtime Boundaries:** Heavy codecs (H.264/HEVC/VP9/AV1, animated GIF/WebP, neural voice denoising `RNNoise`/`DeepFilterNet`, and CSS-print-fidelity EPUB→PDF) display accurate `WebCodecs`/`WebAudio`/`CLI/API` badges and emit deterministic native `filefusion` CLI commands / optional REST API offload payloads.
- **Mobile/Desktop Native Packaging:** Local host builds run cleanly for Rust, WASM, Web, and Flutter widget/unit tests; full signed `.dmg`/`.ipa`/`.apk`/`.aab` binaries are built via `.github/workflows/release-artifacts.yml` upon pushing a `v*` tag.
