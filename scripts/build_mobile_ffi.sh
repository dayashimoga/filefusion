#!/usr/bin/env bash
# Builds native Rust FFI artifacts for FileFusion Mobile (`16.2.1`):
#   - Android: `libflutter_bridge.so` (arm64-v8a, x86_64) via `cargo-ndk`
#   - iOS:     `flutter_bridge.xcframework` (macOS + Xcode required)
set -euo pipefail

CRATE_DIR="crates/flutter-bridge"
ANDROID_OUT="apps/mobile/android/app/src/main/jniLibs"
IOS_OUT="apps/mobile/ios/Frameworks"

if [[ "${1:-all}" == "android" || "${1:-all}" == "all" ]]; then
  echo "Building Android libflutter_bridge.so (arm64-v8a, x86_64)..."
  cargo ndk -t arm64-v8a -t x86_64 -o "$ANDROID_OUT" build --release --manifest-path "$CRATE_DIR/Cargo.toml" --lib
fi

if [[ "${1:-all}" == "ios" || "${1:-all}" == "all" ]]; then
  if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "Skipping iOS .xcframework build (requires macOS + Xcode)."
    exit 0
  fi
  echo "Building iOS flutter_bridge.xcframework..."
  cargo build --release --manifest-path "$CRATE_DIR/Cargo.toml" --lib --target aarch64-apple-ios
  cargo build --release --manifest-path "$CRATE_DIR/Cargo.toml" --lib --target aarch64-apple-ios-sim
  mkdir -p "$IOS_OUT"
  rm -rf "$IOS_OUT/flutter_bridge.xcframework"
  xcodebuild -create-xcframework \
    -library target/aarch64-apple-ios/release/libflutter_bridge.a \
    -library target/aarch64-apple-ios-sim/release/libflutter_bridge.a \
    -output "$IOS_OUT/flutter_bridge.xcframework"
fi
