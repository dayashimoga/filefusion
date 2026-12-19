# Skill — `wasm-studio-parity`

**Purpose:** Ensure `packages/filefusion_wasm` exports and `apps/web` studios remain functionally and semantically aligned with `crates/file-core` and `apps/cli`.

## Checklist
1. **Magic-Byte & MIME Parity:** Verify container signature checks (including ISO Base Media `ftyp*`, PNG, JPEG, WebP, PDF, ZIP/EPUB/OOXML, FLAC, MP3, OGG, Matroska) return identical format IDs and MIME types in both `crates/file-core` and `packages/filefusion_wasm`.
2. **Non-Blocking Execution:** Confirm heavy compression, parsing, and preview extraction execute inside Web Workers, emitting structured progress events and supporting cancellation.
3. **Binary vs Text Preview Safety:** Confirm studios that render text previews block raw binary MIME types and offer 1-click smart routing to the compatible studio.
4. **Studio Intake Isolation:** Confirm studio file lists filter strictly by compatible media domain without cross-studio leakage, surfacing a non-intrusive badge when incompatible items are hidden.
5. **Verification Commands:**
   ```powershell
   cargo test -p filefusion-wasm; if ($LASTEXITCODE -ne 0) { exit 1 }
   pnpm --dir packages/filefusion_wasm test; if ($LASTEXITCODE -ne 0) { exit 1 }
   pnpm --dir apps/web check; if ($LASTEXITCODE -ne 0) { exit 1 }
   pnpm --dir apps/web build; if ($LASTEXITCODE -ne 0) { exit 1 }
   ```
