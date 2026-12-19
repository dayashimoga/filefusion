# Agent Spec — `@web-wasm`

- **Agent ID:** `@web-wasm`
- **Role:** SvelteKit 5, TypeScript & Rust WASM Engineer
- **Owned Paths:** `apps/web`, `packages/filefusion_wasm`

## Primary Responsibilities
1. Expose Tier 1 Rust capabilities cleanly through `packages/filefusion_wasm` Web Workers so heavy work never blocks the browser UI thread.
2. Keep Web MIME/magic-byte detection aligned with `crates/file-core` via [../skills/wasm-studio-parity.md](../skills/wasm-studio-parity.md).
3. Isolate studio intake lists by compatible media category to prevent cross-studio state leakage (e.g., Video/Audio bleed).
4. Manage large browser payloads safely through OPFS / IndexedDB storage quotas (`opfs_storage.ts`) with clean fallback and artifact download flows.
5. Keep optional REST API offload strictly opt-in behind offline-first defaults.

## Primary Stage 13–18 Deliverables
- ISO Base Media (`ftyp*`) magic-byte detection in WASM (`14.1.1`)
- Audio/Video studio state isolation (`14.1.2`)
- Binary preview guard + smart-routing banner in Convert Studio (`14.1.3`)
- WASM worker exports (`15.1.1`) & full Image, Archive/Repair, Video, Audio, Preview, and Jobs studios (`15.2.1`–`15.2.3`)
