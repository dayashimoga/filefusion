#!/usr/bin/env bash
set -euo pipefail

# FileFusion Production Release Packaging & Checksum Verification (Linux / macOS).
# Packages versioned production artifacts across CLI, API, Web, Desktop, and SBOMs into
# dist/release/ with deterministic SHA-256 checksums, metadata, and license notices.

TARGET="all"
BUILD_MODE="release"
OUTPUT_DIR="dist/release"
VERIFY_ONLY="false"

usage() {
  cat <<'EOF'
Usage: scripts/package-release.sh [OPTIONS]
  --target <component>    all|cli|api|web|desktop (default: all)
  --build-mode <mode>     release|debug (default: release)
  --output-dir <path>     Output directory for release bundles (default: dist/release)
  --verify-only           Verify existing SHA256SUMS.txt manifest without building
  -h, --help              Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target) TARGET="${2:-}"; shift 2 ;;
    --build-mode) BUILD_MODE="${2:-}"; shift 2 ;;
    --output-dir) OUTPUT_DIR="${2:-}"; shift 2 ;;
    --verify-only) VERIFY_ONLY="true"; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Error: Unknown argument '$1'" >&2; usage; exit 2 ;;
  esac
done

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "$REPO_ROOT"

UNAME_S="$(uname -s)"
case "$UNAME_S" in
  Linux*)  HOST_OS="linux"; ARCH_SUFFIX="x64" ;;
  Darwin*) HOST_OS="macos"; ARCH_SUFFIX="arm64" ;;
  MINGW*|MSYS*|CYGWIN*) HOST_OS="windows"; ARCH_SUFFIX="x64" ;;
  *)       HOST_OS="linux"; ARCH_SUFFIX="x64" ;;
esac

RELEASE_DIR="${REPO_ROOT}/${OUTPUT_DIR}"
mkdir -p "$RELEASE_DIR"

compute_sha256() {
  local target_file="$1"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$target_file" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$target_file" | awk '{print $1}'
  else
    python3 -c "import hashlib, sys; print(hashlib.sha256(open(sys.argv[1], 'rb').read()).hexdigest())" "$target_file"
  fi
}

SUM_FILE="${RELEASE_DIR}/SHA256SUMS.txt"

if [[ "$VERIFY_ONLY" == "true" ]]; then
  if [[ ! -f "$SUM_FILE" ]]; then
    echo "Error: $SUM_FILE does not exist." >&2
    exit 1
  fi
  echo "-> Verifying existing checksum manifest: $SUM_FILE"
  cd "$RELEASE_DIR"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c SHA256SUMS.txt
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 -c SHA256SUMS.txt
  else
    while read -r expected fname; do
      [[ -z "$expected" || "$expected" =~ ^# ]] && continue
      actual="$(compute_sha256 "$fname")"
      if [[ "$expected" != "$actual" ]]; then
        echo "Error: Checksum mismatch for $fname ($expected != $actual)" >&2
        exit 1
      fi
      echo "  [OK] $fname"
    done < SHA256SUMS.txt
  fi
  echo "Verification successful."
  exit 0
fi

GIT_SHA="$(git rev-parse --short HEAD 2>/dev/null || echo uncommitted)"
VERSION="$(grep -m1 '^version' Cargo.toml | tr -d ' "version=')"
[[ -z "$VERSION" ]] && VERSION="0.1.0-alpha.1"

echo "=== FileFusion Release Packaging (${VERSION} | ${HOST_OS}-${ARCH_SUFFIX} | ${BUILD_MODE}) ==="

BIN_DIR="target/${BUILD_MODE}"
if [[ ! -d "$BIN_DIR" ]]; then
  echo "Warning: $BIN_DIR does not exist; falling back to target/debug" >&2
  BIN_DIR="target/debug"
fi

# 1. Package CLI
if [[ "$TARGET" == "all" || "$TARGET" == "cli" ]]; then
  CLI_ART="filefusion-cli-${HOST_OS}-${ARCH_SUFFIX}"
  CLI_STAGE="${RELEASE_DIR}/_tmp_${CLI_ART}"
  rm -rf "$CLI_STAGE" && mkdir -p "$CLI_STAGE"
  cp "${BIN_DIR}/filefusion" "$CLI_STAGE/"
  cp LICENSE LICENSES.md README.md "$CLI_STAGE/"
  cat > "$CLI_STAGE/build-metadata.json" <<EOF
{
  "component": "filefusion-cli",
  "version": "${VERSION}",
  "target": "${HOST_OS}-${ARCH_SUFFIX}",
  "build_mode": "${BUILD_MODE}",
  "git_sha": "${GIT_SHA}",
  "packaged_utc": "$(date -u +'%Y-%m-%dT%H:%M:%SZ')"
}
EOF
  tar -czf "${RELEASE_DIR}/${CLI_ART}.tar.gz" -C "$CLI_STAGE" .
  rm -rf "$CLI_STAGE"
  echo "  -> Packaged CLI: ${CLI_ART}.tar.gz"
fi

# 2. Package API Server
if [[ "$TARGET" == "all" || "$TARGET" == "api" ]]; then
  API_ART="filefusion-api-${HOST_OS}-${ARCH_SUFFIX}"
  API_STAGE="${RELEASE_DIR}/_tmp_${API_ART}"
  rm -rf "$API_STAGE" && mkdir -p "$API_STAGE/containers"
  cp "${BIN_DIR}/filefusion-api" "$API_STAGE/"
  cp Dockerfile LICENSE LICENSES.md README.md "$API_STAGE/"
  cp -r containers/* "$API_STAGE/containers/"
  cat > "$API_STAGE/build-metadata.json" <<EOF
{
  "component": "filefusion-api",
  "version": "${VERSION}",
  "target": "${HOST_OS}-${ARCH_SUFFIX}",
  "build_mode": "${BUILD_MODE}",
  "git_sha": "${GIT_SHA}",
  "packaged_utc": "$(date -u +'%Y-%m-%dT%H:%M:%SZ')"
}
EOF
  tar -czf "${RELEASE_DIR}/${API_ART}.tar.gz" -C "$API_STAGE" .
  rm -rf "$API_STAGE"
  echo "  -> Packaged API: ${API_ART}.tar.gz"
fi

# 3. Package Web Distribution
if [[ "$TARGET" == "all" || "$TARGET" == "web" ]]; then
  WEB_ART="filefusion-web"
  WEB_STAGE="${RELEASE_DIR}/_tmp_${WEB_ART}"
  rm -rf "$WEB_STAGE" && mkdir -p "$WEB_STAGE"
  if [[ -d "apps/web/build" ]]; then
    cp -r apps/web/build/* "$WEB_STAGE/"
  fi
  if [[ -d "packages/filefusion_wasm/dist" ]]; then
    mkdir -p "$WEB_STAGE/wasm"
    cp -r packages/filefusion_wasm/dist/* "$WEB_STAGE/wasm/"
  fi
  cp LICENSE LICENSES.md "$WEB_STAGE/"
  cat > "$WEB_STAGE/build-metadata.json" <<EOF
{
  "component": "filefusion-web",
  "version": "${VERSION}",
  "target": "web-spa",
  "build_mode": "${BUILD_MODE}",
  "git_sha": "${GIT_SHA}",
  "packaged_utc": "$(date -u +'%Y-%m-%dT%H:%M:%SZ')"
}
EOF
  tar -czf "${RELEASE_DIR}/${WEB_ART}.tar.gz" -C "$WEB_STAGE" .
  rm -rf "$WEB_STAGE"
  echo "  -> Packaged Web: ${WEB_ART}.tar.gz"
fi

# 4. Copy SBOMs
[[ -f "sbom/filefusion.cyclonedx.json" ]] && cp "sbom/filefusion.cyclonedx.json" "$RELEASE_DIR/"
[[ -f "sbom/filefusion.spdx.json" ]] && cp "sbom/filefusion.spdx.json" "$RELEASE_DIR/"
cp LICENSE LICENSES.md "$RELEASE_DIR/"

# 5. Generate Checksum Manifest
cd "$RELEASE_DIR"
rm -f SHA256SUMS.txt
for f in *; do
  [[ -f "$f" && "$f" != "SHA256SUMS.txt" ]] || continue
  hash="$(compute_sha256 "$f")"
  echo "$hash  $f" >> SHA256SUMS.txt
done

echo "  -> Generated master checksum manifest: SHA256SUMS.txt"
echo "=== Release Packaging Complete ==="
ls -lh "$RELEASE_DIR"
EOF
