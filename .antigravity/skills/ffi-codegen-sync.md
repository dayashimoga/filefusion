# Skill — `ffi-codegen-sync`

**Purpose:** Regenerate `flutter_rust_bridge` v2 bindings and validate strict DTO/stream parity between `crates/flutter-bridge` and `packages/filefusion_ui`.

## Checklist
1. **Contract Inspection:** Verify every exported Rust DTO (`FrbInspectionReport`, `FrbBatchRequest`, `FrbProgressEvent`, `FrbJobSummary`, `FrbDoctorReport`, `FrbError`, `FrbResourceLimits`) matches its Dart counterpart in `packages/filefusion_ui/lib/src/bridge/` (field names, nullability, enum variants, integer widths).
2. **Codegen Regeneration:** Run `flutter_rust_bridge_codegen generate` targeting `crates/flutter-bridge` → `packages/filefusion_ui/lib/src/bridge/generated/` whenever public FFI signatures change.
3. **Async & Cancellation Semantics:** Confirm `ProgressBus` streams terminate with `is_complete == true` and cooperative `CancellationToken` aborts active work within `<= 500 ms`.
4. **Thin-Shim Rule:** Confirm zero codec/parsing/business logic resides in `crates/flutter-bridge` or Dart bridge wrappers.
5. **Cross-Target Verification:** Verify Rust bridge unit tests (`cargo test -p flutter-bridge`) and Flutter analysis/tests (`flutter analyze`, `flutter test`).
