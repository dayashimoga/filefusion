# FileFusion — User Guide

**Document ID:** `FF-UG-001`  
**Version:** `1.0.0-GA` (`v1.0-GA`)  
**Product Scope:** [REQUIREMENTS.md](REQUIREMENTS.md) | [docs/USE_CASES.md](docs/USE_CASES.md) | [docs/RELEASE_CERTIFICATION.md](docs/RELEASE_CERTIFICATION.md)

---

## 1. Overview & Core Philosophy

FileFusion is a **local-first, privacy-focused, cross-platform file intelligence, transformation, and optimization platform**. Whether you are working via the Desktop GUI, Mobile app, Web browser, CLI, or REST API server, FileFusion guarantees:

- **100% Offline by Default:** File inspection, compression, conversion, deduplication, repair, and PDF editing execute entirely on your machine. No silent cloud uploads.
- **Zero Silent Fidelity Loss:** Pre-flight checks alert you to format differences before execution, and the No-Op Guard ensures optimized files never grow larger than their originals.
- **Sub-500 ms Cancellation:** Stop any long-running batch job instantly without corrupting your filesystem or leaving temporary artifacts.
- **Multi-Platform Support:** Native Desktop (Windows, Linux, macOS), Mobile (Android, iOS), Web (SvelteKit + pure WASM), CLI (`filefusion`), and REST API (`filefusion-api`).

---

## 2. The 14 Studio Interfaces

FileFusion provides 14 dedicated studio environments designed for seamless file workflows:

1. **Workspace / Intake Studio (`UXJ-01`):** Universal drag-and-drop file receiver. Automatically inspects magic bytes, calculates cryptographic hashes (BLAKE3, SHA-256, xxHash64), and warns of extension spoofing.
2. **Compression Studio:** Shrinks images (JPEG, PNG, WebP, AV1), audio (FLAC, Opus, AAC), video, PDFs, and archives using adaptive quality solvers.
3. **Conversion Studio:** Multi-hop cross-media format conversion across 20+ format families with pre-flight warnings and Conversion Fidelity Reports.
4. **PDF Studio:** High-precision PDF manipulation: merge, split, reorder, rotate, crop, watermark, OCR text layer generation, and AES-256 encryption.
5. **Image Studio:** Format transcoding, metadata scrubbing, perceptual hash clustering, and lossless/lossy compression.
6. **Video Studio:** Stream-copy remuxing, video transcoding via FFmpeg, resolution scaling, and audio stream extraction.
7. **Audio Studio:** Audio conversion, bit-rate tuning, and loudness normalization (EBU R128).
8. **Archive Manager:** Safe extraction and creation of ZIP, TAR, Zstandard, and encrypted `.ffenc` archives with built-in path traversal and zip-bomb protection.
9. **OCR & Document Extraction:** Local text extraction from scanned PDFs and images using pure-Rust or Tesseract OCR engines.
10. **File Intelligence Studio:** Deep metadata inspection, EXIF/GPS scrubbing, and privacy audits.
11. **Deduplication & Storage Studio:** 3-stage exact duplicate detection (size $\rightarrow$ 4 KB head/tail $\rightarrow$ BLAKE3), perceptual near-duplicate image clustering, hierarchical treemap analytics, and reversible quarantine cleanup.
12. **File Repair Studio:** Diagnostic salvage and structural repair for damaged PDFs, ZIP containers, and media indexes.
13. **Workflow Studio:** Visual DAG workflow canvas and declarative JSON/YAML automation pipelines with multi-step routing.
14. **Settings & Diagnostics:** Theme toggles (Futuristic Light/Dark), CPU/RAM resource limits, API cloud offload controls, and system health checks (`doctor`).

---

## 3. Command Line Interface (`filefusion`)

The `filefusion` CLI provides scriptable, headless access to all platform capabilities.

### Global Options
- `--json`: Output machine-readable JSON envelopes.
- `--quiet` / `-q`: Suppress informational output.
- `--verbose` / `-v`: Enable detailed debug tracing.

### Core Commands

#### 1. System Diagnostics (`doctor`)
Inspects host capabilities, memory budgets, and tool availability:
```bash
filefusion doctor
filefusion doctor --json
```

#### 2. File Inspection (`inspect`)
Probe file formats, magic bytes, cryptographic digests, and potential extension spoofing:
```bash
filefusion inspect document.pdf
filefusion inspect photos/ --json
```

#### 3. Compression (`compress`)
Compress files or directories with adaptive quality:
```bash
filefusion compress photo.jpg -o photo_opt.jpg
filefusion compress documents/ --profile maximum
```

#### 4. Conversion (`convert`)
Convert between formats with optional pre-flight checks:
```bash
# Check unsupported features without modifying disk
filefusion convert report.docx --to pdf --preflight-only

# Execute conversion
filefusion convert report.docx --to pdf -o report.pdf
```

#### 5. PDF Manipulation (`pdf`)
```bash
filefusion pdf merge -i page1.pdf -i page2.pdf -o combined.pdf
filefusion pdf split -i combined.pdf --pages 1-5 -o part1.pdf
filefusion pdf rotate -i scan.pdf --angle 90 -o rotated.pdf
filefusion pdf watermark -i report.pdf --text "CONFIDENTIAL" -o watermarked.pdf
```

#### 6. Storage Intelligence & Deduplication (`dedup`, `storage`)
```bash
# Find exact duplicates safely
filefusion dedup exact ./data

# Analyze disk space with hierarchical treemap
filefusion storage ./data --json
```

#### 7. Privacy & Metadata (`metadata`)
```bash
# Inspect metadata
filefusion metadata inspect photo.jpg

# Scrub sensitive EXIF and GPS tags
filefusion metadata scrub photo.jpg -o photo_clean.jpg
```

#### 8. SBOM & License Audit (`sbom`)
```bash
filefusion sbom audit
filefusion sbom generate --format cyclonedx -o sbom.json
```

---

## 4. REST API Server (`filefusion-api`)

For server deployments and programmatic integrations, `filefusion-api` exposes an asynchronous REST service with OpenAPI documentation:

### Starting the Server
```bash
filefusion server start --host 0.0.0.0 --port 8080 --workers 4
```

### Key Endpoints
- `GET /health`: Service health and uptime.
- `GET /api/v1/doctor`: Engine capability readiness.
- `GET /api/v1/openapi.json`: OpenAPI 3.1 specification.
- `POST /api/v1/jobs`: Submit asynchronous processing job.
- `GET /api/v1/jobs/{id}`: Poll job status and progress telemetry.
- `GET /api/v1/jobs/{id}/events`: Server-Sent Events (SSE) progress streaming.
- `GET /api/v1/jobs/{id}/result`: Download output artifact.

---

## 5. Security & Privacy Guarantees

- **Path Traversal Protection:** All archive extractions reject parent paths (`..`), absolute roots, DOS devices (`CON`, `PRN`), and NTFS streams.
- **Expansion Bomb Guard:** Saturating math limits compression expansion ratios to 100:1 and maximum uncompressed sizes to 4 GB.
- **XML Security:** Billion Laughs entity expansion and XXE injection vectors are strictly disabled.
- **Non-Root Execution:** Container images run under UID 10001 (`filefusion`) with read-only root filesystems and explicit memory limits (`1024M`).
- **AI Consent Gate:** No file content is ever transmitted to external AI providers without explicit, per-action user approval.
