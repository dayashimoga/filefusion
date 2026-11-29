# FileFusion — Fuzzing Harnesses

**Architecture Reference:** [ARCHITECTURE.md](../ARCHITECTURE.md) §5 (`FF-ARCH-001`) | [SECURITY.md](../SECURITY.md)  
**Requirements:** `FR-SEC-002`, `NFR-SEC-001`  
**Tooling:** `cargo-fuzz` (libFuzzer) & `proptest` (in-tree deterministic property testing)

---

## 1. Overview

FileFusion employs a two-tier fuzzing strategy:
1. **In-Tree Property-Based Testing (`proptest`):** Runs on standard CPU developers machines and cross-platform CI via `cargo test -p validation-engine --test proptest_security` without requiring LLVM compiler instrumentation or nightly toolchains.
2. **Coverage-Guided Continuous Fuzzing (`cargo-fuzz`):** High-throughput libFuzzer harnesses in `fuzz/` suitable for dedicated cluster fuzzing, OSS-Fuzz, and Nightly sanitizers (`ASan`, `MSan`).

---

## 2. Available Fuzz Targets

| Target | Purpose | Primary Invariants |
| :--- | :--- | :--- |
| `fuzz_path_traversal` | Validates archive member path sanitization against zip-slip | Zero traversal (`..`), zero drive prefixes, zero colons, zero reserved DOS devices |
| `fuzz_expansion_budget` | Tests decompression ratio, byte limits, and nesting depth math | Zero panics, strictly enforces mathematical bounds without integer overflow |
| `fuzz_magic_bytes` | Tests binary signature detection on arbitrary byte slices | Zero panics, bounded inspection windows |
| `fuzz_xml_security` | Tests XML/SVG parser against Billion Laughs and XXE payloads | Detects recursive entities and external schemas without stack overflow |

---

## 3. Running Fuzz Targets

### Prerequisites

Ensure the nightly Rust toolchain and `cargo-fuzz` are installed:
```bash
rustup toolchain install nightly
cargo install cargo-fuzz
```

### Executing a Target

```bash
# Run path traversal fuzzer
cargo +nightly fuzz run fuzz_path_traversal

# Run with address sanitizer
cargo +nightly fuzz run fuzz_expansion_budget -- -sanitizer=address

# Run XML/SVG security fuzzer for 60 seconds
cargo +nightly fuzz run fuzz_xml_security -- -max_total_time=60
```
