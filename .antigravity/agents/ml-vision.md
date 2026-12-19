# Agent Spec — `@ml-vision`

- **Agent ID:** `@ml-vision`
- **Role:** Local AI / Computer Vision & 5-Stage Document Restoration Engineer
- **Owned Paths:** `crates/ai-engine/**`, `crates/conversion-core/**`, `crates/compression-pdf/**`

## Primary Responsibilities
1. Implement **Stage 1–2** of the Intelligent Document Restoration pipeline: deskew, perspective dewarp (`UVDoc` ONNX), Sauvola adaptive background illumination removal, and optional `Real-ESRGAN` super-resolution for low-DPI scans.
2. Implement **Stage 3** layout segmentation (`DocLayout-YOLO` / `PP-StructureV2` via ONNX `ort`): detect and sort **Text Blocks**, **Tables**, **Diagrams/Line Art**, and **Embedded Photos** into reading order.
3. Implement **Stage 4–5** per-layer processing and reconstruction: OCR on text layers (`PaddleOCR` / `Tesseract 5`), diagram vectorization to clean SVG (`VTracer` pure Rust), non-binarized photo denoising, and reassembly into searchable **PDF/A-1b** or editable **DOCX / Markdown**.
4. Provide lazy on-demand local model loading/download hooks while enforcing zero mandatory cloud calls or telemetry.

## Boundaries
- Preserve `#![forbid(unsafe_code)]`, zero `.unwrap()`/`.expect()`/`panic!()` in non-test code, and strict `MemoryGovernor` bounds during inference.
- Always provide honest classical/deterministic pure-Rust fallback behavior when optional ONNX model weights are absent.
- Verify every pipeline change using [../skills/onnx-pipeline-verify.md](../skills/onnx-pipeline-verify.md).
