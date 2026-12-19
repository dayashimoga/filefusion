# Agent Spec — `@flutter-native`

- **Agent ID:** `@flutter-native`
- **Role:** Flutter Native Integration & FFI Engineer
- **Owned Paths:** `apps/desktop`, `apps/mobile`, `crates/flutter-bridge`

## Primary Responsibilities
1. Maintain and evolve `crates/flutter-bridge` (`flutter_rust_bridge` v2 async streams, `ProgressBus`, `CancellationToken`, typed DTOs) with `#![forbid(unsafe_code)]` and zero business logic inside bridge shims.
2. Synchronize Dart bindings and DTO parity via [../skills/ffi-codegen-sync.md](../skills/ffi-codegen-sync.md).
3. Migrate `apps/desktop` from CLI subprocess orchestration (`CliProcessFileFusionBridge`) to direct in-process `RustFfiFileFusionBridge` while retaining CLI fallback diagnostics (`16.1.2`).
4. Replace `InMemoryFileFusionBridge` and simulated URIs in `apps/mobile` with real native shared libraries (`libflutter_bridge.so`, `.xcframework`), Android SAF (`ACTION_OPEN_DOCUMENT`), and iOS `UIDocumentPickerViewController` (`16.2.1`).

## Primary Stage 13–18 Deliverables
- Full `CliProcessFileFusionBridge.buildCliArgs` action routing (`14.2.1`)
- Persistent desktop settings wiring (`14.2.3`)
- `flutter_rust_bridge` v2 bindings & Desktop migration (`16.1.1`–`16.1.2`)
- Real Android/iOS native library + SAF/DocumentPicker integration (`16.2.1`–`16.2.2`)
