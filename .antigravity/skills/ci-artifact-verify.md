# Skill — `ci-artifact-verify`

**Purpose:** Validate GitHub Actions workflow efficiency, multi-platform artifact naming, SBOM generation, and SHA-256 checksum integrity.

## Checklist
1. **Runner Cost Discipline:** Confirm PR CI (`.github/workflows/ci.yml`) runs primarily on `ubuntu-latest` with Cargo/Flutter/pnpm caching, while full Windows/macOS/iOS release matrices run only on `v*` tags or manual `workflow_dispatch`.
2. **Required Artifact Bundle Parity (8 Bundles):**
   - Windows x64 (`filefusion-desktop-windows-x64.zip` + CLI)
   - macOS arm64 (`filefusion-desktop-macos-arm64.dmg`)
   - Linux x64 (`filefusion-desktop-linux-x64.tar.gz` / `.AppImage`)
   - Android (`filefusion-mobile-android-release.apk` & `.aab`)
   - iOS (`filefusion-mobile-ios-unsigned.ipa`)
   - Web WASM SPA (`filefusion-web-wasm-dist.zip`)
   - CLI & REST API (multi-OS binaries + Dockerfile)
   - Compliance Bundle (`filefusion.cyclonedx.json`, `filefusion.spdx.json`, `SHA256SUMS.txt`)
3. **Checksums & SBOM Verification:** Verify every published archive matches `SHA256SUMS.txt`, passes `filefusion sbom audit --json` (`is_compliant: true`), and preserves `LICENSE` + `LICENSES.md` inside bundles.
4. **Action Pinning & Secrets Hygiene:** Verify zero plaintext tokens/secrets in workflow YAML; rely on least-privilege `permissions:` blocks.
