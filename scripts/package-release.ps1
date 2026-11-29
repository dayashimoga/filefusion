<#
.SYNOPSIS
    FileFusion Production Release Packaging & Checksum Verification (Windows / PowerShell).
.DESCRIPTION
    Packages versioned production artifacts across CLI, API, Web, Desktop, and SBOMs into
    dist/release/ with deterministic SHA-256 checksums, metadata, and license notices.
#>
[CmdletBinding()]
param(
    [ValidateSet("all", "cli", "api", "web", "desktop")]
    [string]$Target = "all",

    [ValidateSet("release", "debug")]
    [string]$BuildMode = "release",

    [string]$OutputDir = "dist/release",

    [switch]$VerifyOnly
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot

function Get-HostPlatform {
    if ($IsWindows -or $env:OS -eq "Windows_NT") { return "windows" }
    if ($IsMacOS) { return "macos" }
    return "linux"
}

function Write-Utf8NoBomLf {
    param([string]$Path, [string]$Content)
    $normalized = ($Content -replace "`r`n", "`n").TrimEnd("`n") + "`n"
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($Path, $normalized, $utf8NoBom)
}

try {
    $hostOs = Get-HostPlatform
    $archSuffix = if ($hostOs -eq "macos") { "arm64" } else { "x64" }
    $releaseDir = Join-Path $RepoRoot $OutputDir
    New-Item -ItemType Directory -Force -Path $releaseDir | Out-Null

    $gitSha = (git rev-parse --short HEAD 2>$null)
    if (-not $gitSha) { $gitSha = "uncommitted" }

    # Resolve version from root Cargo.toml
    $cargoToml = Get-Content (Join-Path $RepoRoot "Cargo.toml") -Raw
    $version = "0.1.0-alpha.1"
    if ($cargoToml -match 'version\s*=\s*"([^"]+)"') {
        $version = $matches[1]
    }

    Write-Host "=== FileFusion Release Packaging ($version | $hostOs-$archSuffix | $BuildMode) ==="

    $sumFile = Join-Path $releaseDir "SHA256SUMS.txt"

    if ($VerifyOnly) {
        if (-not (Test-Path $sumFile)) {
            throw "Cannot verify: $sumFile does not exist."
        }
        Write-Host "-> Verifying existing checksum manifest: $sumFile"
        $lines = Get-Content $sumFile
        $verifiedCount = 0
        foreach ($line in $lines) {
            if ([string]::IsNullOrWhiteSpace($line) -or $line.StartsWith("#")) { continue }
            $parts = $line -split "\s+", 2
            if ($parts.Length -ne 2) { continue }
            $expectedHash = $parts[0].Trim().ToLowerInvariant()
            $fileName = $parts[1].TrimStart(".", "/", "\")
            $filePath = Join-Path $releaseDir $fileName
            if (-not (Test-Path $filePath)) {
                throw "Checksum verification failed: file '$fileName' not found in $releaseDir"
            }
            $actualHash = (Get-FileHash -Path $filePath -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($expectedHash -ne $actualHash) {
                throw "Checksum mismatch for '$fileName'! Expected: $expectedHash, Actual: $actualHash"
            }
            Write-Host "  [OK] $fileName ($expectedHash)"
            $verifiedCount++
        }
        Write-Host "Verification successful: $verifiedCount files verified against SHA256SUMS.txt"
        exit 0
    }

    $binDir = Join-Path $RepoRoot "target\$BuildMode"
    if (-not (Test-Path $binDir)) {
        Write-Warning "$binDir does not exist; checking target\debug fallback"
        $binDir = Join-Path $RepoRoot "target\debug"
    }

    $packagedFiles = @()

    # 1. Package CLI
    if ($Target -in @("all", "cli")) {
        $cliArtifact = "filefusion-cli-$hostOs-$archSuffix"
        $cliStage = Join-Path $releaseDir "_tmp_$cliArtifact"
        New-Item -ItemType Directory -Force -Path $cliStage | Out-Null
        try {
            $cliBin = if ($hostOs -eq "windows") { "filefusion.exe" } else { "filefusion" }
            $cliSrc = Join-Path $binDir $cliBin
            if (Test-Path $cliSrc) {
                Copy-Item $cliSrc $cliStage -Force
            } else {
                throw "CLI binary not found at $cliSrc. Build it first with cargo build -p filefusion-cli."
            }
            Copy-Item (Join-Path $RepoRoot "LICENSE") $cliStage -Force
            Copy-Item (Join-Path $RepoRoot "LICENSES.md") $cliStage -Force
            Copy-Item (Join-Path $RepoRoot "README.md") $cliStage -Force

            $meta = [ordered]@{
                component     = "filefusion-cli"
                version       = $version
                target        = "$hostOs-$archSuffix"
                build_mode    = $BuildMode
                git_sha       = $gitSha
                packaged_utc  = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
            }
            Write-Utf8NoBomLf -Path (Join-Path $cliStage "build-metadata.json") -Content ($meta | ConvertTo-Json -Depth 4)

            $zipOut = Join-Path $releaseDir "$cliArtifact.zip"
            if (Test-Path $zipOut) { Remove-Item $zipOut -Force }
            Compress-Archive -Path "$cliStage\*" -DestinationPath $zipOut -Force
            $packagedFiles += "$cliArtifact.zip"
            Write-Host "  -> Packaged CLI: $cliArtifact.zip"
        } finally {
            Remove-Item $cliStage -Recurse -Force -ErrorAction SilentlyContinue
        }
    }

    # 2. Package API Server
    if ($Target -in @("all", "api")) {
        $apiArtifact = "filefusion-api-$hostOs-$archSuffix"
        $apiStage = Join-Path $releaseDir "_tmp_$apiArtifact"
        New-Item -ItemType Directory -Force -Path $apiStage | Out-Null
        try {
            $apiBin = if ($hostOs -eq "windows") { "filefusion-api.exe" } else { "filefusion-api" }
            $apiSrc = Join-Path $binDir $apiBin
            if (Test-Path $apiSrc) {
                Copy-Item $apiSrc $apiStage -Force
            } else {
                throw "API binary not found at $apiSrc. Build it first with cargo build -p filefusion-api."
            }
            Copy-Item (Join-Path $RepoRoot "Dockerfile") $apiStage -Force
            New-Item -ItemType Directory -Force -Path (Join-Path $apiStage "containers") | Out-Null
            Copy-Item (Join-Path $RepoRoot "containers\*") (Join-Path $apiStage "containers") -Recurse -Force
            Copy-Item (Join-Path $RepoRoot "LICENSE") $apiStage -Force
            Copy-Item (Join-Path $RepoRoot "LICENSES.md") $apiStage -Force
            Copy-Item (Join-Path $RepoRoot "README.md") $apiStage -Force

            $meta = [ordered]@{
                component     = "filefusion-api"
                version       = $version
                target        = "$hostOs-$archSuffix"
                build_mode    = $BuildMode
                git_sha       = $gitSha
                packaged_utc  = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
            }
            Write-Utf8NoBomLf -Path (Join-Path $apiStage "build-metadata.json") -Content ($meta | ConvertTo-Json -Depth 4)

            $zipOut = Join-Path $releaseDir "$apiArtifact.zip"
            if (Test-Path $zipOut) { Remove-Item $zipOut -Force }
            Compress-Archive -Path "$apiStage\*" -DestinationPath $zipOut -Force
            $packagedFiles += "$apiArtifact.zip"
            Write-Host "  -> Packaged API Server: $apiArtifact.zip"
        } finally {
            Remove-Item $apiStage -Recurse -Force -ErrorAction SilentlyContinue
        }
    }

    # 3. Package Web Application & WASM
    if ($Target -in @("all", "web")) {
        $webArtifact = "filefusion-web"
        $webStage = Join-Path $releaseDir "_tmp_$webArtifact"
        New-Item -ItemType Directory -Force -Path $webStage | Out-Null
        try {
            $webBuild = Join-Path $RepoRoot "apps\web\build"
            if (Test-Path $webBuild) {
                Copy-Item "$webBuild\*" $webStage -Recurse -Force
            } else {
                # Fallback: copy apps/web static or build root
                Write-Warning "apps/web/build directory not found. Packaging apps/web static source."
                New-Item -ItemType Directory -Force -Path (Join-Path $webStage "static") | Out-Null
                Copy-Item (Join-Path $RepoRoot "apps\web\static\*") (Join-Path $webStage "static") -Recurse -Force
            }

            # Copy WASM artifacts if present
            $wasmDist = Join-Path $RepoRoot "packages\filefusion_wasm\dist"
            if (Test-Path $wasmDist) {
                New-Item -ItemType Directory -Force -Path (Join-Path $webStage "wasm") | Out-Null
                Copy-Item "$wasmDist\*" (Join-Path $webStage "wasm") -Recurse -Force
            }

            Copy-Item (Join-Path $RepoRoot "LICENSE") $webStage -Force
            Copy-Item (Join-Path $RepoRoot "LICENSES.md") $webStage -Force

            $meta = [ordered]@{
                component     = "filefusion-web"
                version       = $version
                target        = "web-spa"
                build_mode    = $BuildMode
                git_sha       = $gitSha
                packaged_utc  = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
            }
            Write-Utf8NoBomLf -Path (Join-Path $webStage "build-metadata.json") -Content ($meta | ConvertTo-Json -Depth 4)

            $zipOut = Join-Path $releaseDir "$webArtifact.zip"
            if (Test-Path $zipOut) { Remove-Item $zipOut -Force }
            Compress-Archive -Path "$webStage\*" -DestinationPath $zipOut -Force
            $packagedFiles += "$webArtifact.zip"
            Write-Host "  -> Packaged Web Distribution: $webArtifact.zip"
        } finally {
            Remove-Item $webStage -Recurse -Force -ErrorAction SilentlyContinue
        }
    }

    # 4. Copy SBOMs
    $sbomCyclone = Join-Path $RepoRoot "sbom\filefusion.cyclonedx.json"
    $sbomSpdx = Join-Path $RepoRoot "sbom\filefusion.spdx.json"
    if (Test-Path $sbomCyclone) {
        Copy-Item $sbomCyclone $releaseDir -Force
        $packagedFiles += "filefusion.cyclonedx.json"
        Write-Host "  -> Included CycloneDX SBOM: filefusion.cyclonedx.json"
    }
    if (Test-Path $sbomSpdx) {
        Copy-Item $sbomSpdx $releaseDir -Force
        $packagedFiles += "filefusion.spdx.json"
        Write-Host "  -> Included SPDX SBOM: filefusion.spdx.json"
    }

    # 5. Copy Licenses
    Copy-Item (Join-Path $RepoRoot "LICENSE") $releaseDir -Force
    Copy-Item (Join-Path $RepoRoot "LICENSES.md") $releaseDir -Force

    # 6. Generate Master Checksums
    $allFiles = Get-ChildItem -Path $releaseDir -File | Where-Object { $_.Name -ne "SHA256SUMS.txt" } | Sort-Object Name
    $sumLines = foreach ($f in $allFiles) {
        $hash = (Get-FileHash -Path $f.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $($f.Name)"
    }
    Write-Utf8NoBomLf -Path $sumFile -Content ($sumLines -join "`n")
    Write-Host "  -> Generated master checksum manifest: SHA256SUMS.txt ($($allFiles.Count) entries)"

    # 7. Self-Verify Checksum Manifest
    Write-Host "-> Self-verifying SHA256SUMS.txt..."
    foreach ($line in (Get-Content $sumFile)) {
        if ([string]::IsNullOrWhiteSpace($line)) { continue }
        $parts = $line -split "\s+", 2
        $expected = $parts[0].Trim().ToLowerInvariant()
        $fname = $parts[1].Trim()
        $actual = (Get-FileHash -Path (Join-Path $releaseDir $fname) -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($expected -ne $actual) {
            throw "Self-verification failed for $fname! $expected != $actual"
        }
    }

    Write-Host "=== Release Packaging Complete ==="
    Write-Host "Release artifacts directory: $releaseDir"
    Get-ChildItem -Path $releaseDir -File | Select-Object Name, Length, LastWriteTime | Format-Table -AutoSize
} finally {
    Pop-Location
}
