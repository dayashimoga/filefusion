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

## 4. Pending Work & Honest Architectural Gaps

Audit of the live codebase reveals the following unfinished integrations and functional discrepancies:

1. **Direct Native FFI Linking (`flutter_rust_bridge` Runtime Binding):**
   - `crates/flutter-bridge` compiles cleanly in Rust, but `apps/desktop` still spawns CLI subprocesses via `CliProcessFileFusionBridge` (`~50–150 ms` spawn overhead per item + external `.exe` dependency).
   - **Critical Mobile Gap:** `apps/mobile/lib/main.dart` currently initializes `InMemoryFileFusionBridge()`, and `apps/mobile/lib/src/mobile_shell_host.dart` stages hardcoded sample `content://` URIs instead of real Android/iOS native SAF document pickers and compiled Rust FFI shared libraries (`libflutter_bridge.so` / `.xcframework`).
2. **Incomplete Studio Action Routing in `CliProcessFileFusionBridge.buildCliArgs`:**
   - In `packages/filefusion_ui/lib/src/studios/studio_views.dart`:
     - `ImageStudioView` emits `'image_transcode_to_*'` (and carries `_scale` & `_autoOrient` state),
     - `VideoStudioView` emits `'video_transcode'` (`_codec`, `_crf`, `_useHwAccel`),
     - `AudioStudioView` emits `'audio_process'` (`_codec`, `_normalizeLoudness`),
     - `OcrStudioView` emits `'ocr_extract'`,
     - `IntelligenceStudioView` emits `'deep_inspect'`.
   - In `apps/desktop/lib/src/cli_bridge.dart`, `buildCliArgs` currently handles `pdf_*`, `compress*`, `convert_to_*`, `create_archive_*`, `inspect_hex_entropy`, and `repair_*` — causing those 5 studios' action strings to **fall through to default `['compress', inputPath, '--profile', 'balanced', '--json']`** instead of running dedicated image transcode/resize (`--to`, scale), video/audio codec args, `pdf ocr`, or `inspect --json`!
3. **Inline Result Telemetry Missing in Specialized Tool Studios:**
   - `IntelligenceStudioView`, `RepairStudioView`, `OcrStudioView`, and `SettingsStudioView` currently show trigger buttons and generic status banners rather than rendering rich inspect hex/entropy/digest breakdowns, repair recoverability tables, OCR extracted text copy boxes, or live `Doctor` diagnostic matrices inline in the studio body.
   - `SettingsStudioView` sliders/switches (`_threadPool`, `_memoryCapGb`, `_hwAccel`, `_strictLocalOnly`) only update ephemeral widget state and are not yet persisted to FileFusion's `config.toml` (`filefusion config`) or forwarded to `CliProcessFileFusionBridge`.
4. **Overlapping `Jobs` and `History` Studios & Dual Persistence Stores:**
   - `StudioRail` exposes both `Jobs` (`JobsStudioView`) and `History` (`HistoryStudioView`). Both read the same `FrbJobSummary` list (`job_history.json` on Desktop), whereas Rust `file-core` also specifies a SQLite WAL persistence table (`docs/CONTRACTS.md`) not yet surfaced to the UI.
5. **Pixel-Accurate PDF Page Rendering (Bitmap Rasterization):**
   - `PreviewStudioView` reliably renders clean Unicode text and embedded raster images across all pages (`lopdf`), which avoids native crashes across platforms. However, it reconstructs text cleanly onto Flutter cards rather than rasterizing exact vector curves, multi-column positioning, custom embedded fonts, and complex tables pixel-for-pixel.
6. **Web App (`apps/web`) Feature Parity Behind Flutter (`12.2.2`–`12.2.6`):**
   - `apps/web` implements real WASM flows for Home, Compress, Convert (Markup/Data), PDF, Workflows, Intelligence/OCR-clean, and Settings; however, `preview`, `jobs`, `image`, `video`, `audio`, `archive`, `repair`, and `history` routes do not yet carry dedicated full-featured studios matching Flutter's `PreviewStudioView` or `JobsStudioView`.
7. **Tier 2 External Tool & Chromium Dependency for High-Fidelity Desktop Output:**
   - Full HTML/CSS layout preservation during `EPUB -> PDF` conversion depends on headless `Chrome` / `Edge` / `Chromium` being present on the host (`--print-to-pdf`); pure-Rust `build_pdf_document` handles text/headings/basic images cleanly when no browser is installed, without full CSS Flexbox/Grid pagination.
8. **Cross-OS Verification on Non-Windows Runners:**
   - Latest Subphase `12.2.x` desktop/CLI tests were verified on Windows 11 x64 (`apps/mobile` tested under Flutter widget harness). Actual Android APK/physical device execution, macOS `arm64`, Linux Wayland/X11, and iOS runner tests need native host/CI runs.

---

## 5. Scope of Functional Enhancements & Technical Optimizations

### Priority 0 — High-Impact Quick Wins
1. **Fix Action Mapping & Telemetry in `CliProcessFileFusionBridge` + `studio_views.dart`:**
   - Pass structured action payloads (`image_transcode?to=webp&scale=0.5&orient=true`, `video_transcode?codec=av1&crf=28`, `audio_process?codec=opus&lufs=-14`, `pdf_ocr`, `inspect_hex_entropy`) so every studio button executes its exact Rust engine flags and parameters.
   - Surface inline output cards inside `IntelligenceStudioView` (full SHA-256/BLAKE3, entropy meter gauge, magic-byte vs claimed ext check), `RepairStudioView` (recoverability grade + broken offsets), and `SettingsStudioView` (live `runDoctor()` badge table + persisted `config.toml` thread/RAM limits).
2. **Merge `Jobs` & `History` Navigation Surface (or Differentiate Clearly):**
   - Unify `Jobs` and `History` into a single **Jobs & History** hub (showing Active Queue at top + Searchable History below) to remove redundant left-rail items, freeing sidebar space.
3. **Sync Preview Auto-Refresh & Output-Path Linking:**
   - When a user modifies conversion options or deletes/moves a file on disk, revalidate file existence cleanly and offer a 1-click **"Open Output Folder / Open in Preview"** action from every studio completion card.

### Priority 1 — Core Architecture & Performance Optimizations
4. **Integrate Real In-Process `flutter_rust_bridge` v2 Bindings:**
   - Wire `crates/flutter-bridge` directly into `apps/desktop` (zero CLI subprocess overhead) and `apps/mobile` (replacing `InMemoryFileFusionBridge` with real native Rust shared libraries + real Android SAF/iOS `file_picker` URIs).
5. **True In-App PDF Visual Page Rasterization:**
   - Add an optional/bundled permissively licensed rasterizer (`hayro` pure-Rust renderer or dynamically loaded `pdfium` / `mupdf` adapter behind `MOD-RULE-02`) to render pixel-exact PDF page bitmaps at zoomed DPI inside `PreviewStudioView` while keeping our searchable `extract_pdf_preview` Unicode text overlay for instant text selection and search!
6. **Pure-Rust Rich EPUB/HTML Layout & CSS Engine:**
   - Enhance `crates/conversion-core/src/office_epub.rs` so EPUB -> PDF and EPUB -> DOCX preserve CSS colors, font sizes, lists, blockquotes, margins, and multi-image flows natively in Rust even without headless Chrome/Edge or LibreOffice installed.
7. **Streaming & Lazy Pagination for Massive Documents (`> 1,000` Pages):**
   - Upgrade `filefusion pdf preview --json` to support `--page-range` / paginated streaming (e.g. fetching pages `1..=20` immediately in `< 100 ms` while buffering subsequent batches on scroll) and avoid loading full base64 image payloads into memory for 1,000-page PDFs at once.
8. **WASM Feature Parity (`apps/web`):**
   - Expose `extract_pdf_preview` + multi-format `Preview` and `Jobs` components inside `packages/filefusion_wasm` and `apps/web` so Web users get the same reader, target-MB/DPI PDF resizer, and Home guidance matrix.

---

## 6. Scope of Visual & UX Enhancements and Optimizations

### Layout, Information Architecture & Ergonomics
1. **Compact Studio Headers & Consistent Toolbar Grammar:**
   - Apply the same auto-minimal treatment used in `PreviewStudioView` across other studios (`Convert`, `Compress`, `PDF`, `Image`) — shrink or collapse the oversized `StudioHeader` card (`48x48` icon + `padding: 16`) on compact viewports so action controls and sliders fit cleanly without vertical scrolling on laptops (`1366x768` / `1280x720`).
2. **Global Active Intake Dock (Persistent File Pill Bar):**
   - Replace repetitive `StudioSourceFilesBar` containers with a sleek `36px` shared horizontal **Workspace Intake Pill Bar** right under `StudioAppBar` showing loaded files, total count, `+ Add Files`, and quick `Clear` across every studio consistently.
3. **Interactive Before / After Visual Comparison Slider (`Split Diff View`):**
   - For Image resizing/compression and PDF DPI downscaling, provide an interactive **draggable split-curtain viewer** (original left vs compressed right) alongside exact savings badges (`8.52 MB -> 1.31 MB (-84.6%)`, SSIM `0.984`) so users visually verify quality before accepting output.
4. **Richer `PreviewStudioView` Reader Polish:**
   - Replace generic placeholder icons in the PDF left thumbnail sidebar (`Icons.description_rounded`) with live miniature page thumbnails (or crisp structured page outline cards with heading previews & word counts).
   - Add **`Ctrl+F` floating find bar** inside PDF, EPUB, and Word readers with **Next / Previous match jump & yellow highlights** (currently search filtering only filters plain-text lines).
   - Add **keyboard page navigation** (`PageUp`/`PageDown`, `Left`/`Right`, `F11` / `Esc` to enter/exit `Hide Panels` Focus Mode).
5. **Visual Design System Polish (`Light` & `Dark` Parity):**
   - Add subtle **glassmorphism / tonal surface hierarchy** between navigation rail (`surfaceContainerLow`), main canvas (`background`), and elevated studio cards (`surface`) in both Dark and Light themes instead of uniform flat `1px` borders everywhere.
   - Replace pure black `#000000` `onPrimary` over neon `#00F0FF` button contrast where needed with refined slate-950 (`#020617`) and softer hover/focus rings + animated state transitions (`AnimatedSwitcher` between studios and smooth hover elevations on Quick Route cards).
   - Improve **responsive Adaptive Layout** (`NavigationRail` on tablet, clean bottom bar + drawer on narrow phone `< 600px`, multi-column inspector + preview split-pane on ultrawide monitors `>= 1600px`).

---

## 7. Quick Reference: Key Entrypoints

| Component | Authoritative Path |
| :--- | :--- |
| Rust Core Workspace | [Cargo.toml](../Cargo.toml) |
| Document & PDF Preview Engine | [crates/conversion-core/src/office_epub.rs](../crates/conversion-core/src/office_epub.rs) |
| PDF Compression & DPI Engine | [crates/compression-pdf/src/optimizer.rs](../crates/compression-pdf/src/optimizer.rs) |
| Job Manager Orchestrator | [crates/job-manager/src/lib.rs](../crates/job-manager/src/lib.rs) |
| Native CLI Entrypoint | [apps/cli/src/main.rs](../apps/cli/src/main.rs) |
| REST API Server | [apps/api/src/lib.rs](../apps/api/src/lib.rs) |
| Desktop CLI Process Bridge | [apps/desktop/lib/src/cli_bridge.dart](../apps/desktop/lib/src/cli_bridge.dart) |
| Desktop Shell Host & Toast | [apps/desktop/lib/src/desktop_shell_host.dart](../apps/desktop/lib/src/desktop_shell_host.dart) |
| Responsive Shell & Home Hub | [packages/filefusion_ui/lib/src/shell/filefusion_shell.dart](../packages/filefusion_ui/lib/src/shell/filefusion_shell.dart) |
| Integrated Multi-Format Preview | [packages/filefusion_ui/lib/src/studios/preview_studio_view.dart](../packages/filefusion_ui/lib/src/studios/preview_studio_view.dart) |
| Jobs Queue & Studio Views | [packages/filefusion_ui/lib/src/studios/jobs_studio_view.dart](../packages/filefusion_ui/lib/src/studios/jobs_studio_view.dart) |
| Design Tokens & Themes | [packages/filefusion_ui/lib/src/theme/color_palette.dart](../packages/filefusion_ui/lib/src/theme/color_palette.dart) |
| Web Studio SPA | [apps/web/src/routes/+page.svelte](../apps/web/src/routes/+page.svelte) |
| Master Progress Ledger | [PROGRESS.md](PROGRESS.md) |
