param(
    [string]$WalletPath = ""
)

$ErrorActionPreference = "Stop"

function Convert-ToWslPath {
    param([Parameter(Mandatory = $true)][string]$WindowsPath)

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

function Set-DeclareId {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [Parameter(Mandatory = $true)][string]$ProgramId
    )

    $source = Get-Content -LiteralPath $FilePath -Raw
    $updated = [regex]::Replace($source, 'declare_id!\(".*?"\);', "declare_id!(`"$ProgramId`");", 1)

    if ($source -eq $updated) {
        throw "Failed to update declare_id! in $FilePath"
    }

    Set-Content -LiteralPath $FilePath -Value $updated -NoNewline
}

function Set-HardcodedProgramId {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [Parameter(Mandatory = $true)][string]$ExpectLabel,
        [Parameter(Mandatory = $true)][string]$ProgramId
    )

    $source = Get-Content -LiteralPath $FilePath -Raw
    $pattern = 'Pubkey::from_str\(".*?"\)(\s*\r?\n\s*\.expect\("' + [regex]::Escape($ExpectLabel) + '"\);)'
    $updated = [regex]::Replace($source, $pattern, "Pubkey::from_str(`"$ProgramId`")`${1}", 1)

    if ($source -eq $updated) {
        throw "Failed to update hardcoded program id in $FilePath"
    }

    Set-Content -LiteralPath $FilePath -Value $updated -NoNewline
}

function Update-AnchorProgramsSection {
    param(
        [Parameter(Mandatory = $true)][string]$Content,
        [Parameter(Mandatory = $true)][string]$SectionName,
        [Parameter(Mandatory = $true)][hashtable]$ProgramIds,
        [Parameter(Mandatory = $true)][string[]]$ProgramNames
    )

    $pattern = "(?ms)(^\[programs\.$SectionName\]\r?\n)(.*?)(?=^\[|\z)"
    return [regex]::Replace($Content, $pattern, {
        param($match)
        $body = ($ProgramNames | ForEach-Object { "$_ = `"$($ProgramIds[$_])`"" }) -join [Environment]::NewLine
        return "$($match.Groups[1].Value)$body$([Environment]::NewLine)"
    }, 1)
}

$repoRoot = Split-Path -Parent $PSScriptRoot
$wslExe = Get-Command wsl.exe -ErrorAction SilentlyContinue
if (-not $wslExe) {
    throw "wsl.exe was not found. Install WSL2 or run this script on a machine with WSL enabled."
}

if ([string]::IsNullOrWhiteSpace($WalletPath)) {
    $WalletPath = Join-Path $repoRoot "wallets\\localnet-admin.json"
}

$programNames = Get-ChildItem -LiteralPath (Join-Path $repoRoot "programs") -Directory |
    Select-Object -ExpandProperty Name |
    Sort-Object

$targetDeploy = Join-Path $repoRoot "target\\deploy"
New-Item -ItemType Directory -Force -Path $targetDeploy | Out-Null
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $WalletPath) | Out-Null

$walletFileName = Split-Path -Leaf $WalletPath
$tempRoot = Join-Path $env:TEMP ("cossack-rotate-keys-" + [guid]::NewGuid().ToString("N"))
$tempTargetDeploy = Join-Path $tempRoot "target\\deploy"
$tempWalletDir = Join-Path $tempRoot "wallets"
$tempRootWsl = $null
$programIds = @{}
$walletAddress = $null

try {
    New-Item -ItemType Directory -Force -Path $tempTargetDeploy | Out-Null
    New-Item -ItemType Directory -Force -Path $tempWalletDir | Out-Null

    $tempRootWsl = Convert-ToWslPath -WindowsPath $tempRoot
    $wslCommands = @(
        "set -euo pipefail",
        "cd '$tempRootWsl'",
        "[ -f ~/.cargo/env ] && source ~/.cargo/env || true",
        "mkdir -p target/deploy wallets"
    )

    foreach ($programName in $programNames) {
        $wslCommands += "solana-keygen new --no-bip39-passphrase --silent --force -o 'target/deploy/$programName-keypair.json'"
    }

    $wslCommands += "solana-keygen new --no-bip39-passphrase --silent --force -o 'wallets/$walletFileName'"
    $generateCommand = $wslCommands -join "; "

    & $wslExe.Source bash -lc $generateCommand
    if ($LASTEXITCODE -ne 0) {
        throw "WSL key rotation failed with exit code $LASTEXITCODE"
    }

    foreach ($programName in $programNames) {
        $sourceKeypairPath = Join-Path $tempTargetDeploy "$programName-keypair.json"
        $destinationKeypairPath = Join-Path $targetDeploy "$programName-keypair.json"

        if (-not (Test-Path -LiteralPath $sourceKeypairPath)) {
            throw "Program keypair was not created: $sourceKeypairPath"
        }

        $programId = (& $wslExe.Source bash -lc "set -euo pipefail; [ -f ~/.cargo/env ] && source ~/.cargo/env || true; cd '$tempRootWsl'; solana-keygen pubkey 'target/deploy/$programName-keypair.json'").Trim()
        if ([string]::IsNullOrWhiteSpace($programId)) {
            throw "Failed to derive program id for $programName"
        }

        $programIds[$programName] = $programId
        Copy-Item -LiteralPath $sourceKeypairPath -Destination $destinationKeypairPath -Force
    }

    $tempWalletPath = Join-Path $tempWalletDir $walletFileName
    if (-not (Test-Path -LiteralPath $tempWalletPath)) {
        throw "Deploy wallet was not created: $tempWalletPath"
    }

    $walletAddress = (& $wslExe.Source bash -lc "set -euo pipefail; [ -f ~/.cargo/env ] && source ~/.cargo/env || true; cd '$tempRootWsl'; solana-keygen pubkey 'wallets/$walletFileName'").Trim()
    if ([string]::IsNullOrWhiteSpace($walletAddress)) {
        throw "Failed to derive deploy wallet address"
    }

    Copy-Item -LiteralPath $tempWalletPath -Destination $WalletPath -Force
}
finally {
    Remove-IfExists -Path $tempRoot
}

foreach ($programName in $programNames) {
    $keypairPath = Join-Path $targetDeploy "$programName-keypair.json"
    if (-not (Test-Path -LiteralPath $keypairPath)) {
        throw "Program keypair was not created: $keypairPath"
    }

    Set-DeclareId -FilePath (Join-Path $repoRoot "programs\$programName\src\lib.rs") -ProgramId $programIds[$programName]
}

Set-HardcodedProgramId `
    -FilePath (Join-Path $repoRoot "programs\resource_manager\src\instructions\mint_resource.rs") `
    -ExpectLabel "valid search program id" `
    -ProgramId $programIds["search"]
Set-HardcodedProgramId `
    -FilePath (Join-Path $repoRoot "programs\resource_manager\src\instructions\burn_resource.rs") `
    -ExpectLabel "valid crafting program id" `
    -ProgramId $programIds["crafting"]
Set-HardcodedProgramId `
    -FilePath (Join-Path $repoRoot "programs\item_nft\src\instructions\mint_item.rs") `
    -ExpectLabel "valid crafting program id" `
    -ProgramId $programIds["crafting"]
Set-HardcodedProgramId `
    -FilePath (Join-Path $repoRoot "programs\item_nft\src\instructions\burn_item.rs") `
    -ExpectLabel "valid marketplace program id" `
    -ProgramId $programIds["marketplace"]
Set-HardcodedProgramId `
    -FilePath (Join-Path $repoRoot "programs\magic_token\src\instructions\mint_magic.rs") `
    -ExpectLabel "valid marketplace program id" `
    -ProgramId $programIds["marketplace"]

$anchorTomlPath = Join-Path $repoRoot "Anchor.toml"
$anchorToml = Get-Content -LiteralPath $anchorTomlPath -Raw
$anchorToml = Update-AnchorProgramsSection -Content $anchorToml -SectionName "localnet" -ProgramIds $programIds -ProgramNames $programNames
$anchorToml = Update-AnchorProgramsSection -Content $anchorToml -SectionName "devnet" -ProgramIds $programIds -ProgramNames $programNames
Set-Content -LiteralPath $anchorTomlPath -Value $anchorToml -NoNewline

Write-Host "New deploy wallet: $walletAddress"
foreach ($programName in $programNames) {
    Write-Host "$programName`: $($programIds[$programName])"
}
