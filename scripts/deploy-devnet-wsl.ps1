param(
    [switch]$SkipBuild,
    [string]$WalletPath = "",
    [switch]$SkipBalanceCheck,
    [string]$ProgramName = ""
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
    throw "wsl.exe was not found. Install WSL2 or run the deploy from a machine with WSL enabled."
}

if ([string]::IsNullOrWhiteSpace($WalletPath)) {
    $WalletPath = Join-Path $repoRoot "wallets\\localnet-admin.json"
}

if (-not (Test-Path -LiteralPath $WalletPath)) {
    throw "Wallet file not found: $WalletPath"
}

if (-not $SkipBuild) {
    & powershell.exe -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "build-local.ps1")
    if ($LASTEXITCODE -ne 0) {
        throw "build-local failed with exit code $LASTEXITCODE"
    }
}

$requiredPaths = @(
    (Join-Path $repoRoot "Anchor.toml"),
    (Join-Path $repoRoot "Cargo.toml"),
    (Join-Path $repoRoot "Cargo.lock"),
    (Join-Path $repoRoot "target"),
    (Join-Path $repoRoot "programs")
)

foreach ($requiredPath in $requiredPaths) {
    if (-not (Test-Path -LiteralPath $requiredPath)) {
        throw "Required path not found: $requiredPath"
    }
}

$tempRoot = Join-Path $env:TEMP ("cossack-anchor-deploy-" + [guid]::NewGuid().ToString("N"))
$tempPrograms = Join-Path $tempRoot "programs"
$tempTarget = Join-Path $tempRoot "target"
$tempWallets = Join-Path $tempRoot "wallets"

try {
    New-Item -ItemType Directory -Force -Path $tempRoot | Out-Null

    foreach ($file in @("Anchor.toml", "Cargo.toml", "Cargo.lock")) {
        Copy-Item -LiteralPath (Join-Path $repoRoot $file) -Destination (Join-Path $tempRoot $file) -Force
    }

    Copy-Tree -Source (Join-Path $repoRoot "programs") -Destination $tempPrograms
    Copy-Tree -Source (Join-Path $repoRoot "target") -Destination $tempTarget
    Copy-Tree -Source (Join-Path $repoRoot "wallets") -Destination $tempWallets

    $tempRootWsl = Convert-ToWslPath -WindowsPath $tempRoot
    $walletFileName = Split-Path -Leaf $WalletPath
    $walletRelative = "./wallets/$walletFileName"

    if (-not $SkipBalanceCheck) {
        & $wslExe.Source bash -lc "set -euo pipefail; cd '$tempRootWsl'; [ -f ~/.cargo/env ] && source ~/.cargo/env || true; solana balance -u devnet -k '$walletRelative'"
        if ($LASTEXITCODE -ne 0) {
            throw "solana balance failed with exit code $LASTEXITCODE"
        }
    }

    $anchorDeployCommand = "anchor deploy --provider.cluster devnet --provider.wallet '$walletRelative'"
    if (-not [string]::IsNullOrWhiteSpace($ProgramName)) {
        $anchorDeployCommand += " --program-name '$ProgramName'"
    }

    & $wslExe.Source bash -lc "set -euo pipefail; cd '$tempRootWsl'; [ -f ~/.cargo/env ] && source ~/.cargo/env || true; anchor --version; $anchorDeployCommand"
    if ($LASTEXITCODE -ne 0) {
        throw "anchor deploy failed with exit code $LASTEXITCODE"
    }
}
finally {
    Remove-IfExists -Path $tempRoot
}
