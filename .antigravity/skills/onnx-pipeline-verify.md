# Skill — `onnx-pipeline-verify`

**Owner:** `@ml-vision` · **Scope:** `crates/ai-engine`, `crates/conversion-core`, `crates/compression-pdf`

---

## Purpose
Verify lazy ONNX model loading, offline privacy compliance, memory safety, and semantic layer-separation fidelity across the 5-stage **Intelligent Document Restoration** pipeline.

## Checklist
1. **Zero Mandatory Network Calls:** Confirm model weights load from local cache (`~/.filefusion/models` or configured path) and never download silently without explicit user opt-in.
2. **Honest Fallback:** Confirm missing `.onnx` model files degrade gracefully with typed warnings and real deterministic pure-Rust processing (e.g., Sauvola thresholding, deskew, classical contour detection) — never fake outputs.
3. **Bounded Memory:** Verify image tensors and tile buffers enforce `MemoryGovernor` ceilings (tile large scans >= 300 DPI rather than allocating unbounded full-frame FP32 tensors).
4. **Cancellation (`<= 500 ms`):** Confirm `ctx.check_cancelled()?` is checked between pipeline stages, tiles, and OCR/vectorization pages.
5. **Layer-Separation Sanity:** Validate that bounding boxes for `Text`, `Table`, `Diagram`, and `Photo` regions are normalized (`[0..1]` or valid pixel bounds), non-empty, and sorted in top-to-bottom reading order with zero overlap panics.
6. **Verification Commands (PowerShell 5.1):**
   ```powershell
   cargo fmt --all -- --check; if ($LASTEXITCODE -ne 0) { exit 1 }
   cargo clippy -p ai-engine -p conversion-core -p compression-pdf --all-targets -- -D warnings; if ($LASTEXITCODE -ne 0) { exit 1 }
   cargo test -p ai-engine -p conversion-core -p compression-pdf --locked; if ($LASTEXITCODE -ne 0) { exit 1 }
   ```
