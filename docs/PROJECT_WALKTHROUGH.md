# FileFusion — Comprehensive Project Walkthrough, Current State & Optimization Roadmap

**Document ID:** `FF-WALK-001`  
**Repository Snapshot:** Release Tag `v1.1.0` (`c877d20` on `origin/main` & `origin/develop`)  
**Updated:** `2026-12-19`  
**Status:** All **Stages 13–19 (`v1` + `v2`)** complete and verified across Rust (20 crates), WASM, Web, Flutter UI, Desktop, and Mobile.

---

## 1. Local Experience: How FileFusion Looks, Feels & Runs Today (`v1.1.0`)

FileFusion is a **100% local-first, offline-by-default** platform styled in the **Precision Command-Deck** 3-tier tonal Dark theme (`#080C14` void canvas, `#0F1624` surface, `#162033` card, `#1D2940` elevated, `#05080F` recessed well, specular top borders, `#00F0FF` cyan accent with `#020617` high-contrast button text) paired with **Frost Light** (`#F8FAFC` / `#FFFFFF` / `#0369A1`), passing WCAG 2.1 AA contrast across both Web and Flutter.

### Running Locally on This Machine

1. **Windows Native Desktop + Rust CLI (`apps/desktop` + `apps/cli`):**
   - Built release binaries: `target/release/filefusion.exe` (Rust Core CLI) and `apps/desktop/build/windows/x64/runner/Release/filefusion_desktop.exe` (Flutter Desktop shell with sibling `filefusion.exe`).
   - Can also run live in hot-reload development mode:
     ```powershell
     cargo build --release --bin filefusion
     cd apps/desktop
     flutter run -d windows
     ```
2. **SvelteKit 5 + WASM Web Studio (`apps/web`):**
   - Runs purely in-browser via WebAssembly workers (`packages/filefusion_wasm`), with production static SPA build already emitted under `apps/web/build/`:
     ```powershell
     pnpm --dir apps/web preview
     ```
3. **REST API Server (`apps/api`):**
   ```powershell
   cargo run -p filefusion-api
   ```

### First-Impression UI Walkthrough (`v1.1.0` — 7 Core Workspaces)

- **App Bar (`StudioAppBar`) + `36px` Global Intake Dock:** Displays workspace context, natural-language action-capable **`Ctrl+K` Command Palette** (e.g., `"Compress PDF to 2MB"`, `"Restore faded scan"`), live queue badge, `Preview` shortcut, and instant **Dark / Light Theme Toggle**.
- **Consolidated 7-Workspace Navigation Rail (`StudioRail` — Web & Flutter):** `Home`, `Transform` (`Convert`/`Compress`/`OCR`), `PDF & Restore`, `Media Studio` (`Image`/`Video`/`Audio`), `Preview`, `Workflows & Vault` (`Workflows`/`Archive`/`Intelligence`/`Repair`), and `Activity` (`Jobs`/`History`), with **`Settings`** pinned to the rail footer gear button and auto-compacting headers on `<= 1366×768`.
- **Advanced Media & PDF Workbenches (`Stage 15`):**
  - **Image Studio:** Crop/rotate/flip/aspect-ratio canvas, blur/pixelate redaction brush, AVIF export (with honest browser MIME fallback), and draggable **Before/After Split-Curtain Diff** with SSIM & PSNR telemetry.
  - **Audio Studio:** Interactive `<canvas>` waveform visualizer, click-drag trim + fade-in/out handles, 10-band RBJ parametric EQ with presets, adaptive RMS voice denoising (plus local `RNNoise`/`DeepFilterNet` ONNX probe).
  - **Video Studio:** Frame-accurate timeline scrubber (`-1f`/`+1f` step + PNG frame capture), multi-segment cut/merge, crop/scale, subtitle extract/SRT burn-in, and animated `.gif`/`.webp` clip export.
  - **PDF & Restore Studio:** Real Web Worker `extractPdfPreview` inspection, lazy 20-page `--page-range` streaming, drag-drop page-thumbnail reordering, target-MB/DPI downsampling parity, true `Tj`/`TJ` content-stream redaction, vector annotations, and the **Document Restoration Workbench** (Sauvola shadow removal, Text/Table/Diagram/Photo layer overlays, Split-Curtain compare).
- **Local 5-Stage Document Restoration (`Stage 16`, `crates/ai-engine`):** Projection-variance deskew (`<0.6°` residual), `O(W·H)` integral-image Sauvola binarization, 2× bilinear upscale fallback, morphological layout segmentation, scanline SVG diagram vectorization, continuous-tone 3×3 median photo denoising, Markdown assembly, and valid PDF/A-1b XMP (`pdfaid:part=1` conformance `B`) generator — zero silent downloads.
- **Persistent Batch Queue & Efficiency Telemetry (`Stage 14`):** Crash-safe append-only `*.wal.jsonl` WAL store (`crates/job-manager/src/queue_store.rs`), `MB/s per core` / `Peak RSS / Input` / `% Saved / CPU-s` telemetry (`telemetry.rs`), `Paused` filter, drag-to-prioritize, pause/resume/cancel/retry, and live efficiency bars.
- **Offline Licensing & Multi-OS Releases (`Stages 18–19`):** Zero-telemetry `FFLIC1` offline licensing (`Core Free`, `RestoreAddon`, `Pro`, `Teams`, `Enterprise`, `Engine API`, plus standalone `DocumentRestore` module) and `.github/workflows/{ci.yml,release-artifacts.yml}` publishing 8 platform bundles + CycloneDX/SPDX SBOMs + `SHA256SUMS.txt`.

---

## 2. Workspace Architecture Inventory

The repository enforces a **strict 7-tier acyclic crate DAG (`L0`–`L6`)** with `#![forbid(unsafe_code)]`, zero `.unwrap()` / `.expect()` / `panic!()` in non-test code, and **Two-Tier Engine Isolation** (permissive pure-Rust Tier 1 built in + runtime-probed out-of-process Tier 2 CLI adapters).

| Layer | Crates / Apps / Packages | Role |
| :--- | :--- | :--- |
| **`L0` Foundation** | `crates/file-core` | Canonical DTOs, `FileFusionError`, magic-byte detector, bounded `MemoryGovernor`, Tokio/Rayon pools, `<= 500 ms` `CancellationToken`, `StagedPath` atomic commits, config & SQLite schema |
| **`L1` Probes & Quality** | `crates/codec-registry`, `crates/hardware-acceleration`, `crates/quality-engine`, `crates/validation-engine` | `doctor` capability registry & Tier 2 PATH prober, SIMD/NVENC/QSV/AMF/VideoToolbox probes, SSIM/PSNR/entropy/no-op guard, zip-slip/tar-slip/XXE/decompression-bomb guards |
| **`L2` Media & Compression** | `crates/compression-core`, `crates/compression-image`, `crates/compression-archive`, `crates/compression-audio`, `crates/compression-video`, `crates/compression-pdf`, `crates/compression-office` | Compression traits/profiles, Oxipng/MozJPEG/WebP/AVIF + `fast_image_resize`, Zstd/Brotli/LZ4/ZIP/TAR/7Z + `.ffenc` (`Argon2id` + `AES-GCM`/`ChaCha20-Poly1305`), FLAC/WAV/ID3/Sympnonia + FFmpeg adapters, `lopdf` PDF optimizer (target size + DPI + grayscale), OOXML/ODF zip optimizer |
| **`L3` Orchestration Core** | `crates/optimization-engine`, `crates/conversion-core` | Smart codec recommender, quality/size solver, dedup/FastCDC/pHash/treemap/repair; bidirectional format conversion graph (`Markdown`, `HTML`, `TXT`, `CSV`, `JSON`, `YAML`, `XML`, `EPUB`, `DOCX`, `ODT`, `PPTX`, `ODP`, `XLSX`, `ODS`, `PDF`) + `extract_pdf_preview` |
| **`L4` Intelligence** | `crates/ai-engine` | Local extractive summarization, OCR cleanup, smart filenames, prompt-to-workflow DAG synthesis, ONNX header prober, external adapters (`OpenAI`, `Anthropic`, `Gemini`, `Ollama`, `LocalAI`) strictly behind default-disabled privacy/cost consent gate |
| **`L5` Control Plane** | `crates/job-manager` | Concurrent batch scheduler, monotonic `ProgressBus`, workflow DAG executor, cron presets, Stage 4–5 orchestration (`pdf_compress`, `pdf_preview`, `pdf_ocr`, `repair`, `dedup`), `IsolatedProcessRunner` process-group termination |
| **`L6` Applications & Bridges** | `crates/flutter-bridge`, `apps/cli`, `apps/api`, `packages/filefusion_wasm`, `packages/filefusion_ui`, `apps/desktop`, `apps/mobile`, `apps/web` | Typed FFI DTOs/facade, full `filefusion` CLI, Axum OpenAPI REST server (`/api/v1/*`), browser WASM bindings, shared Flutter UI Kit, Desktop host, Mobile host, SvelteKit 5 Web UI |

---

## 3. Implemented Features (What Works Right Now)

### A. Rust Core, CLI & REST API (`crates/*`, `apps/cli`, `apps/api`)
- **File Inspection & Security (`file-core`, `validation-engine`):**
  - Magic-byte signature detection vs extension spoofing checks, Shannon entropy rating, BLAKE3 & SHA-256 digests, recommended action hints.
  - Hardened guards against archive bombs (expansion ratio + uncompressed byte limits + nested depth limits), path traversal (`..`, drive prefixes, NTFS ADS, reserved DOS names, unsafe symlinks), and XML XXE / billion-laughs bombs.
  - `.ffenc` authenticated encryption using `Argon2id` KDF + `AES-256-GCM` / `ChaCha20-Poly1305`.
- **Compression, Resizing & Optimization (`compression-*`, `optimization-engine`):**
  - **Images:** Lossless `oxipng`, JPEG/WebP/AVIF encoding, SIMD Lanczos3 resizing (`fast_image_resize`), EXIF orientation normalization & metadata stripping, empirical SSIM quality binary search solver (`q=40..95`), automatic **No-Op Guard** retaining originals on 0% gain.
  - **PDF:** Target size budget (`--target-size`), raster DPI downsampling (`72` / `150` / `300`), JPEG recompression quality slider, optional grayscale conversion, Flate stream compression, metadata scrub (`crates/compression-pdf/src/optimizer.rs`).
  - **PDF Studio Operations:** Merge, split, rotate, crop, watermarks, AES-256 protection/unlock, signature scan/verify, Tesseract OCR -> searchable PDF/A-1b, and `filefusion pdf preview <INPUT> --json` (decoding PDF 1.5+ `/ObjStm`, `/XRef`, `/ToUnicode` `CMaps`, and embedded JPEG/`FlateDecode` PNG images across all pages).
  - **Archives & Containers:** ZIP, TAR, Zstd, Brotli, LZ4, Gzip, XZ, 7z packing/unpacking (`7z` Tier 2 / `sevenz-rust`), truncated ZIP/PDF header diagnosis and repair.
  - **Storage Intelligence:** Exact duplicate scanner (size -> head/tail -> BLAKE3), FastCDC chunking (`~466 MiB/s`), perceptual image similarity (`pHash`/`dHash`), directory treemaps, quarantine & reversible restore, safe same-volume hardlinks.
- **High-Fidelity Bidirectional Conversion (`conversion-core`):**
  - Multi-hop conversion graph across Markup/Data (`MD`, `HTML`, `TXT`, `CSV`, `TSV`, `JSON`, `YAML`, `XML`) and Rich Documents/Ebooks (`EPUB`, `DOCX`, `ODT`, `PPTX`, `ODP`, `XLSX`, `ODS`, `PDF`).
  - Pre-flight structural warnings (`FR-FID-002`) + conversion fidelity telemetry (`total_pages_available`, `pages_converted`) + `--page-range` selective extraction (`1-3, 5`).
  - **EPUB -> PDF:** OPF container/manifest/spine traversal, relative asset resolution (`resolve_relative_url_to_opf`), layout sanitization, Chromium/Edge headless print adapter (`--virtual-time-budget=10000`) preserving styling/images across 100+ pages, with pure-Rust `build_pdf_document` fallback.
  - **PDF -> EPUB / DOCX:** Image XObject extraction (`DCTDecode` / `FlateDecode`), `word/styles.xml`, OpenXML DrawingML inline images, `OEBPS/stylesheet.css`.
- **Automation & API (`job-manager`, `apps/api`):**
  - Declarative JSON/YAML DAG workflows with cycle validation, conditional routing, directory mirroring, batch naming tokens, UTC cron schedule evaluator.
  - Axum `/api/v1/*` REST API with OpenAPI 3.1 (`/api/v1/openapi.json`), rate limiters, security headers, multipart chunked upload, idempotency keys, async job status & artifact downloads.
- **SBOM & Release Tooling:** CycloneDX v1.5 & SPDX v2.3 generation/audit (`filefusion sbom`), Criterion benchmarks (`PERFORMANCE.md`), PowerShell/Bash packaging scripts with SHA-256 verification.

### B. Flutter Desktop App & Shared UI Kit (`apps/desktop`, `packages/filefusion_ui`)
- **CLI Subprocess Backend (`CliProcessFileFusionBridge`):** Real local process execution of `inspect`, `doctor`, `compress`, `convert`, `pdf`, `archive`, `repair`, and `pdf preview`, with `250 ms` intermediate progress streaming, simultaneous multi-job tracking, `< 500 ms` cooperative process termination, and persistent `job_history.json` under `%APPDATA%/FileFusion`.
- **Interactive Multi-Format `PreviewStudioView`:**
  - **PDF:** Full-document continuous scrollable reader powered by Rust `filefusion pdf preview --json` (all pages decoded cleanly to Unicode + embedded images) with page jump dropdown, thumbnail rail, zoom (`60%–180%`), health/structure inspector, and hardened pure-Dart fallback rejecting binary stream gibberish.
  - **EPUB:** Full-book continuous scrollable visual HTML-to-widget reader (headings, paragraphs, blockquotes, tables, code blocks, embedded ZIP images), Dark/Sepia/Light/Black themes, font scaling (`12–32pt`), chapter TOC, and raw markup toggle.
  - **Word (`DOCX`/`ODT`/`RTF`):** A4 formatted reader rendering paragraphs, headings, tables (`<w:tbl>`), and embedded media (`word/_rels/document.xml.rels`).
  - **PowerPoint (`PPTX`/`ODP`):** Continuous slide-deck reader with slide thumbnails, speaker notes, and embedded images.
  - **Excel/Calc (`XLSX`/`ODS`) & Markup/Code (`MD`, `HTML`, `JSON`, `CSV`, `YAML`, `.rs`, `.dart`, etc.):** Multi-sheet data tables, Markdown/HTML rendered vs source view, search highlight, and `Wrap Lines` horizontal scrolling toggle.
  - **Images (`PNG`, `JPG`, `WebP`, `GIF`, `BMP`, `ICO`):** Interactive pan/zoom viewer.
  - **Focus Mode (`Hide Panels`):** Collapses side rail, app bar, studio banner, and file strip into a single compact toolbar.
- **Responsive Mobile Shell (`apps/mobile`):** Material 3 4-tab layout (`Intake`, `Workflows`, `Studios`, `Settings`), collapsible navigation rail breakpoint (`< 720px`), `ScopedStorageBridge` scaffold.
- **Web App (`apps/web` + `packages/filefusion_wasm`):** Complete dark/light theme system, WASM file inspection/compression/markup conversion, PDF tool controls, Visual Workflow DAG Canvas, Intelligence/OCR-clean tabs, OPFS/IndexedDB storage quota manager, DiffViewer modal, and optional REST API offload client.

### C. Verified Automated Test Suites (Current Counts on `v1.1.0` / `c877d20`)
- **Rust Workspace (20 crates):** `cargo fmt --all -- --check` (**0 diffs**), `cargo clippy --workspace --all-targets -- -D warnings` (**0 warnings**), `cargo test --workspace --locked` (**PASS** across all 20 crates, security corpus `17/17`, `proptest` `4/4`, license/SBOM `7/7`, doc-tests).
- **WASM & Web:** `packages/filefusion_wasm` `tsc` PASS & Vitest (**19/19**); `apps/web` `svelte-check` (**0 errors, 0 warnings**), Vitest (**21/21 files, 93/93 tests**), `vite build` **PASS**.
- **Flutter:** `dart format --set-exit-if-changed --line-length=120` (**63 files, 0 diffs**), `flutter analyze` (**0 issues** across `filefusion_ui`, `desktop`, `mobile`), `packages/filefusion_ui` (**85/85**), `apps/desktop` (**14/14**), `apps/mobile` (**8/8**).

---

## 4. What Shipped in Stages 13–19 (`v1.0.0-ga` → `v1.1.0`) vs. Future Optional Upgrades

### Resolved Since Baseline (`bf3aec5` → `c877d20`)
- ✅ **Desktop Action Routing & Persistent Settings (`14.2.1`–`14.2.3`):** `CliProcessFileFusionBridge.buildCliArgs` routes structured payloads for Image, Video, Audio, OCR, and Deep Inspect; `SettingsStudioView` persists to `config.toml` with live `runDoctor()` diagnostics.
- ✅ **Inline Telemetry & `Workflows & Vault` Strip (`14.2.2`, `18.2.2`):** Added BLAKE3/entropy/spoof cards, repair grade cards, OCR copyable text panes, Vault telemetry strip, and 1-click **Open in Preview / Open Output Folder** completion cards.
- ✅ **Web WASM Full Studio Parity (`15.1.1`–`15.2.3` `v1` + `15.1.1`–`15.2.2` `v2`):** Dedicated **Image** (crop/rotate/aspect/redaction/AVIF/Split-Curtain PSNR+SSIM), **Audio** (waveform trim/fades/10-band EQ/voice denoise/LUFS), **Video** (timeline scrubber/segments/crop/scale/SRT/GIF+WebP), **PDF & Restore** (worker `extractPdfPreview`, lazy 20-page batches, drag-drop reordering, true redaction, vector annotations, live Sauvola/layout Restore Workbench), **Archive & Repair** (`FFW1` AES-256-GCM), **Preview**, and **Activity** (OPFS downloads + pause/resume/retry + efficiency meters).
- ✅ **In-Process FFI & Adaptive Mobile (`16.1.1`–`16.2.2` `v1`):** `crates/flutter-bridge` v2 async streams, Desktop `RustFfiFileFusionBridge` (`< 10 ms` call overhead), Android SAF + iOS `UIDocumentPickerViewController` channels, and `<600px` / `600–1199px` / `>=1200px` responsive breakpoints.
- ✅ **Local 5-Stage Document Restoration (`16.1.1`–`16.2.2` `v2`):** Pure-Rust deskew (`<0.6°` residual), `O(W·H)` Sauvola shadow removal, 2× bilinear fallback, morphological Text/Table/Diagram/Photo segmentation, SVG run-length vectorization, non-binarizing 3×3 median photo denoise, Markdown assembly, and PDF/A-1b XMP generator.
- ✅ **7 Core Workspaces, `36px` Global Intake Dock & Precision Command-Deck Theme (`18.1.1`–`18.2.1` `v2`):** Consolidated left rail on both Web and Flutter, pinned bottom Settings gear, `#080C14` 3-tier tonal Dark theme + Frost Light parity, specular top borders, and natural-language `Ctrl+K` intent parser (`"Compress PDF to 2MB"`).
- ✅ **Offline Commercial Tiers & Multi-OS CI/CD (`18.1.1`, `19.1.1`, `18.2.1`–`18.2.3`):** `Core Free`, `RestoreAddon`, `Pro`, `Teams`, `Enterprise`, `Engine API`, standalone `DocumentRestore` module, and `.github/workflows/{ci.yml,release-artifacts.yml}` triggered by tag **`v1.1.0`**.

### Remaining Optional Native-Crate / Hardware Upgrades (Future `v1.2+`)
1. **Drop-In Optional External Crates (currently zero-dep / `--locked` safe):**
   - `rusqlite` behind `crates/job-manager/src/queue_store.rs` (currently crash-safe append-only `*.wal.jsonl` + atomic snapshot compaction).
   - `ed25519-dalek` behind `LicenseSignatureVerifier` in `crates/file-core/src/license.rs` (currently constant-time keyed `BLAKE3` MAC).
   - `ort` (ONNX Runtime) + optional local downloads for `uvdoc.onnx`, `realesrgan_x2.onnx`, `doclayout_yolo.onnx`, `rnnoise.onnx`, and `deepfilternet.onnx` (currently honest local-disk probes with deterministic pure-Rust fallbacks).
   - `vtracer` full bezier spline tracing alongside `crates/ai-engine/src/reconstruct.rs` scanline SVG vectorizer.
   - `hayro` or dynamic `pdfium` adapter for pixel-exact PDF bitmap rasterization alongside `extract_pdf_preview` searchable Unicode overlay.
2. **Physical Device / Non-Windows Host Validation:**
   - Release artifacts for macOS `arm64`, Linux `x64`, Android APK/AAB, and iOS unsigned IPA are built via `.github/workflows/release-artifacts.yml` on tag `v1.1.0` (`ANDROID_NDK_HOME`, Xcode, and VS C++ desktop workload are absent on this local Windows host).
3. **Browser-Side Heavy Media Offload:**
   - H.264/HEVC/VP9/AV1 transcoding, multi-segment FFmpeg concat, SRT burn-in, animated GIF/WebP encoding, and native AVIF fallback emit exact copyable CLI commands / optional REST API offload payloads when running in static browser mode.

---

## 5. Quick Reference: Key Entrypoints (`v1.1.0`)

| Component | Authoritative Path |
| :--- | :--- |
| Rust Core Workspace | [Cargo.toml](../Cargo.toml) |
| Offline Licensing & Tiers | [crates/file-core/src/license.rs](../crates/file-core/src/license.rs) |
| Document Restoration Pipeline (Stages 1–5) | [crates/ai-engine/src/restoration.rs](../crates/ai-engine/src/restoration.rs), [layout.rs](../crates/ai-engine/src/layout.rs), [reconstruct.rs](../crates/ai-engine/src/reconstruct.rs) |
| Audio DSP Enhancer (10-Band EQ / Denoise) | [crates/compression-audio/src/enhancer.rs](../crates/compression-audio/src/enhancer.rs) |
| Video Edit Plan & Filtergraph | [crates/compression-video/src/edit_plan.rs](../crates/compression-video/src/edit_plan.rs) |
| PDF Content Redaction & Annotations | [crates/compression-pdf/src/redact.rs](../crates/compression-pdf/src/redact.rs) |
| Persistent WAL Queue & Efficiency Telemetry | [crates/job-manager/src/queue_store.rs](../crates/job-manager/src/queue_store.rs), [telemetry.rs](../crates/job-manager/src/telemetry.rs) |
| WASM Worker Bridge & Image Transform | [packages/filefusion_wasm/src/worker.ts](../packages/filefusion_wasm/src/worker.ts) |
| Web 7-Workspace Navigation & Dock | [apps/web/src/lib/navigation/studios.ts](../apps/web/src/lib/navigation/studios.ts), [GlobalIntakeDock.svelte](../apps/web/src/lib/components/navigation/GlobalIntakeDock.svelte) |
| Web Media, PDF & Restore Studios | [ImageStudio.svelte](../apps/web/src/lib/components/studios/ImageStudio.svelte), [AudioStudio.svelte](../apps/web/src/lib/components/studios/AudioStudio.svelte), [VideoStudio.svelte](../apps/web/src/lib/components/studios/VideoStudio.svelte), [PdfStudio.svelte](../apps/web/src/lib/components/studios/PdfStudio.svelte), [RestoreWorkbench.svelte](../apps/web/src/lib/components/studios/RestoreWorkbench.svelte) |
| Precision Command-Deck Theme & `Ctrl+K` | [theme.css](../apps/web/src/lib/theme/theme.css), [palette_actions.ts](../apps/web/src/lib/components/palette/palette_actions.ts), [color_palette.dart](../packages/filefusion_ui/lib/src/theme/color_palette.dart) |
| Flutter Shared UI Kit & Parity Cards | [packages/filefusion_ui/lib/filefusion_ui.dart](../packages/filefusion_ui/lib/filefusion_ui.dart) |
| Master Progress Ledger | [PROGRESS.md](PROGRESS.md) |
| GitHub Actions Release Matrix | [.github/workflows/release-artifacts.yml](../.github/workflows/release-artifacts.yml) |
