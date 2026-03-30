param(
    [switch]$SkipBuild
)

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

function Copy-Tree {
    param(
        [Parameter(Mandatory = $true)][string]$Source,
        [Parameter(Mandatory = $true)][string]$Destination
    )

    Remove-IfExists -Path $Destination
    $null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Destination)
    Copy-Item -LiteralPath $Source -Destination $Destination -Recurse -Force
}

function Remove-IfExists {
    param([Parameter(Mandatory = $true)][string]$Path)

    if (Test-Path -LiteralPath $Path) {
        Remove-Item -LiteralPath $Path -Recurse -Force
    }
}

$repoRoot = Split-Path -Parent $PSScriptRoot
$wslExe = Get-Command wsl.exe -ErrorAction SilentlyContinue
if (-not $wslExe) {
    throw "wsl.exe was not found. Install WSL2 or run the command on a machine with WSL enabled."
}

if (-not $SkipBuild) {
    & powershell.exe -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "build-local.ps1")
    if ($LASTEXITCODE -ne 0) {
        throw "build-local failed with exit code $LASTEXITCODE"
    }
}

$tempRoot = Join-Path $env:TEMP ("cossack-anchor-test-" + [guid]::NewGuid().ToString("N"))
$tempPrograms = Join-Path $tempRoot "programs"
$tempScripts = Join-Path $tempRoot "scripts"
$tempTests = Join-Path $tempRoot "tests"
$tempWallets = Join-Path $tempRoot "wallets"
$tempTarget = Join-Path $tempRoot "target"
$tempNodeModules = Join-Path $tempRoot "node_modules"
$tempTools = Join-Path $tempRoot "tools"

try {
    New-Item -ItemType Directory -Force -Path $tempRoot | Out-Null

    foreach ($file in @("Anchor.toml", "Cargo.toml", "Cargo.lock", "package.json", "package-lock.json", "tsconfig.json")) {
        Copy-Item -LiteralPath (Join-Path $repoRoot $file) -Destination (Join-Path $tempRoot $file) -Force
    }

    Copy-Tree -Source (Join-Path $repoRoot "programs") -Destination $tempPrograms
    Copy-Tree -Source (Join-Path $repoRoot "scripts") -Destination $tempScripts
    Copy-Tree -Source (Join-Path $repoRoot "tests") -Destination $tempTests
    Copy-Tree -Source (Join-Path $repoRoot "wallets") -Destination $tempWallets
    Copy-Tree -Source (Join-Path $repoRoot "target") -Destination $tempTarget
    Copy-Tree -Source (Join-Path $repoRoot "node_modules") -Destination $tempNodeModules

    $toolsPath = Join-Path $repoRoot "tools"
    if (Test-Path -LiteralPath $toolsPath) {
        Copy-Tree -Source $toolsPath -Destination $tempTools
    }

    $tempRootWsl = Convert-ToWslPath -WindowsPath $tempRoot

    & $wslExe.Source bash -lc "set -euo pipefail; cd '$tempRootWsl'; [ -f ~/.cargo/env ] && source ~/.cargo/env || true; anchor --version; anchor test --skip-build --skip-deploy --skip-local-validator"
    if ($LASTEXITCODE -ne 0) {
        throw "anchor test failed with exit code $LASTEXITCODE"
    }
}
finally {
    Remove-IfExists -Path $tempRoot
}
