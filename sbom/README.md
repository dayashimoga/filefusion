# FileFusion — Software Bill of Materials (SBOM)

This directory contains machine-readable Software Bill of Materials (SBOM) specifications for FileFusion (`NFR-QA-001`, `ADR-002`, `MOD-RULE-05`).

## Specifications Provided

1. **`filefusion.cyclonedx.json`**: CycloneDX v1.5 JSON Software Bill of Materials schema.
   - Standard: [CycloneDX v1.5 JSON Schema](http://cyclonedx.org/schema/bom-1.5.json)
   - Covers: All 20 FileFusion workspace application crates and 366 third-party Rust libraries.
   - Components include: Package names, versions, purls (`pkg:cargo/<name>@<version>`), declared SPDX license expressions, and source repository references.

2. **`filefusion.spdx.json`**: SPDX v2.3 JSON Software Bill of Materials specification.
   - Standard: [SPDX 2.3 Specification](https://spdx.github.io/spdx-spec/v2.3/)
   - Document ID: `SPDXRef-DOCUMENT`
   - Covers: Root package `filefusion` and complete dependency package graph with purl external references and concluded licenses.

## Generation & Verification

The SBOM files can be regenerated or audited using either:
- **CLI Subcommand:** `filefusion sbom generate --format cyclonedx` or `filefusion sbom audit`
- **Script:** `node scripts/generate_sboms.js`
- **Cargo Deny:** `cargo deny check licenses advisories`
- **Cargo Audit:** `cargo audit --ignore RUSTSEC-2026-0245`

## License Policy & Two-Tier Isolation

All statically linked Rust dependencies strictly adhere to permissive, commercially compatible licenses (`MIT`, `Apache-2.0`, `BSD-2/3-Clause`, `ISC`, `Zlib`, `MPL-2.0`, `CC0-1.0`, `BSL-1.0`, `Unicode`, `NCSA`, `0BSD`, `Unlicense`) as documented in [LICENSES.md](../LICENSES.md) and enforced by [deny.toml](../deny.toml). Copyleft dependencies (`GPL`, `AGPL`, `SSPL`) are strictly forbidden from Tier 1 compilation.
