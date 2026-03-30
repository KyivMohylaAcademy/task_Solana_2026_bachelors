$ErrorActionPreference = "Stop"

function Convert-ToWslPath {
    param(
        [Parameter(Mandatory = $true)][string]$WindowsPath
    )

    $resolved = (Resolve-Path -LiteralPath $WindowsPath).Path
    $normalized = $resolved -replace "\\", "/"

    if ($normalized -notmatch "^([A-Za-z]):/(.+)$") {
        throw "Unsupported Windows path: $WindowsPath"
    }

    $drive = $Matches[1].ToLowerInvariant()
    $rest = $Matches[2]
    return "/mnt/$drive/$rest"
}

function Remove-IfExists {
    param([Parameter(Mandatory = $true)][string]$Path)

    if (Test-Path -LiteralPath $Path) {
        Remove-Item -LiteralPath $Path -Recurse -Force
    }
}

function Copy-Tree {
    param(
        [Parameter(Mandatory = $true)][string]$Source,
        [Parameter(Mandatory = $true)][string]$Destination
    )

    Remove-IfExists -Path $Destination
    $null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Destination)
    Copy-Item -LiteralPath $Source -Destination $Destination -Recurse -Force
}

$repoRoot = Split-Path -Parent $PSScriptRoot
$wslExe = Get-Command wsl.exe -ErrorAction SilentlyContinue
if (-not $wslExe) {
    throw "wsl.exe was not found. Install WSL2 or run the build from a machine with WSL enabled."
}

$tempRoot = Join-Path $env:TEMP ("cossack-anchor-build-" + [guid]::NewGuid().ToString("N"))
$tempPrograms = Join-Path $tempRoot "programs"
$tempWallets = Join-Path $tempRoot "wallets"
$tempTarget = Join-Path $tempRoot "target"
$repoTarget = Join-Path $repoRoot "target"

try {
    New-Item -ItemType Directory -Force -Path $tempRoot | Out-Null

    foreach ($file in @("Anchor.toml", "Cargo.toml", "Cargo.lock")) {
        Copy-Item -LiteralPath (Join-Path $repoRoot $file) -Destination (Join-Path $tempRoot $file) -Force
    }

    Copy-Tree -Source (Join-Path $repoRoot "programs") -Destination $tempPrograms

    $walletsPath = Join-Path $repoRoot "wallets"
    if (Test-Path -LiteralPath $walletsPath) {
        Copy-Tree -Source $walletsPath -Destination $tempWallets
    }

    if (Test-Path -LiteralPath $repoTarget) {
        $repoDeploy = Join-Path $repoTarget "deploy"
        if (Test-Path -LiteralPath $repoDeploy) {
            Copy-Tree -Source $repoDeploy -Destination (Join-Path $tempTarget "deploy")
        }
    }

    $tempRootWsl = Convert-ToWslPath -WindowsPath $tempRoot

    & $wslExe.Source bash -lc "set -euo pipefail; cd '$tempRootWsl'; [ -f ~/.cargo/env ] && source ~/.cargo/env || true; anchor --version; anchor build -- --features testing"
    if ($LASTEXITCODE -ne 0) {
        throw "anchor build failed with exit code $LASTEXITCODE"
    }

    $deploySource = Join-Path $tempTarget "deploy"
    $idlSource = Join-Path $tempTarget "idl"
    $typesSource = Join-Path $tempTarget "types"

    if (-not (Test-Path -LiteralPath $deploySource)) {
        throw "Build succeeded but target/deploy was not produced in the temporary workspace."
    }

    $null = New-Item -ItemType Directory -Force -Path $repoTarget

    foreach ($artifactDir in @("deploy", "idl", "types")) {
        $sourcePath = Join-Path $tempTarget $artifactDir
        if (Test-Path -LiteralPath $sourcePath) {
            Copy-Tree -Source $sourcePath -Destination (Join-Path $repoTarget $artifactDir)
        }
    }
}
finally {
    Remove-IfExists -Path $tempRoot
}
