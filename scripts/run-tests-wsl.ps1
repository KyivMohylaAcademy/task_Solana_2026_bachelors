param(
    [string[]]$TestFiles = @(
        "tests/1_initialize.ts",
        "tests/2_search.ts",
        "tests/3_crafting.ts",
        "tests/4_marketplace.ts"
    ),
    [string]$ArtifactsDir = "",
    [string]$WalletPath = "",
    [int]$BaseRpcPort = 8930,
    [switch]$Build
)

$ErrorActionPreference = "Stop"

if (Get-Variable -Name PSNativeCommandUseErrorActionPreference -ErrorAction SilentlyContinue) {
    $PSNativeCommandUseErrorActionPreference = $false
}

function Resolve-Executable {
    param(
        [Parameter(Mandatory = $true)][string]$LocalPath,
        [Parameter(Mandatory = $true)][string[]]$CommandNames
    )

    if (Test-Path -LiteralPath $LocalPath) {
        return $LocalPath
    }

    foreach ($commandName in $CommandNames) {
        $command = Get-Command $commandName -ErrorAction SilentlyContinue
        if ($command) {
            return $command.Source
        }
    }

    throw "Executable not found. Checked local path '$LocalPath' and commands: $($CommandNames -join ', ')"
}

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

function Get-LogText {
    param([string]$Path)

    if (-not (Test-Path -LiteralPath $Path)) {
        return "<missing>"
    }

    $content = Get-Content -LiteralPath $Path -Encoding utf8 -Tail 100
    if (-not $content) {
        return "<empty>"
    }

    return ($content -join [Environment]::NewLine)
}

function Assert-LastExitCodeZero {
    param(
        [Parameter(Mandatory = $true)][string]$Action,
        [string]$Details = ""
    )

    if ($LASTEXITCODE -eq 0) {
        return
    }

    if ([string]::IsNullOrWhiteSpace($Details)) {
        throw "$Action failed with exit code $LASTEXITCODE."
    }

    throw "$Action failed with exit code $LASTEXITCODE. $Details"
}

function Assert-WslAvailable {
    $wsl = Get-Command wsl.exe -ErrorAction SilentlyContinue
    if (-not $wsl) {
        throw "wsl.exe was not found. Install WSL2 or run tests from a machine with WSL enabled."
    }

    $wslOutput = & $wsl.Source bash -lc "command -v solana-test-validator >/dev/null" 2>&1
    if ($LASTEXITCODE -ne 0) {
        $details = ($wslOutput | Out-String).Trim()
        throw "WSL preflight failed. Ensure WSL2 is accessible from this PowerShell session and `solana-test-validator` is available in WSL PATH. Details: $details"
    }
}

function Stop-StaleCossackValidators {
    $wsl = Get-Command wsl.exe -ErrorAction SilentlyContinue
    if (-not $wsl) {
        return
    }

    & $wsl.Source bash -lc "pkill -f '/tmp/cossack-' >/dev/null 2>&1 || true" | Out-Null
}

function Test-TcpPortAvailable {
    param([Parameter(Mandatory = $true)][int]$Port)

    $listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $Port)
    try {
        $listener.Start()
        return $true
    }
    catch {
        return $false
    }
    finally {
        try {
            $listener.Stop()
        }
        catch {
        }
    }
}

function Get-FreeTcpPort {
    $listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
    try {
        $listener.Start()
        return ([System.Net.IPEndPoint]$listener.LocalEndpoint).Port
    }
    finally {
        $listener.Stop()
    }
}

function Get-SuitePorts {
    param(
        [Parameter(Mandatory = $true)][int]$PreferredRpcPort,
        [Parameter(Mandatory = $true)][int]$PreferredFaucetPort
    )

    if ((Test-TcpPortAvailable -Port $PreferredRpcPort) -and (Test-TcpPortAvailable -Port $PreferredFaucetPort)) {
        return @{
            RpcPort = $PreferredRpcPort
            FaucetPort = $PreferredFaucetPort
        }
    }

    return @{
        RpcPort = Get-FreeTcpPort
        FaucetPort = Get-FreeTcpPort
    }
}

function New-ValidatorFailureMessage {
    param(
        [Parameter(Mandatory = $true)][string]$RpcUrl,
        [Parameter(Mandatory = $true)][string]$StdoutLog,
        [Parameter(Mandatory = $true)][string]$StderrLog,
        [string]$Prefix = "Validator startup failed."
    )

    $stdoutText = Get-LogText -Path $StdoutLog
    $stderrText = Get-LogText -Path $StderrLog

    return @"
$Prefix
RPC URL: $RpcUrl
STDOUT log: $StdoutLog
STDERR log: $StderrLog

--- validator stdout ---
$stdoutText

--- validator stderr ---
$stderrText
"@
}

function Wait-Validator {
    param(
        [Parameter(Mandatory = $true)][string]$RpcUrl,
        [Parameter(Mandatory = $true)][string]$SolanaExe,
        [Parameter(Mandatory = $true)][System.Diagnostics.Process]$ValidatorProcess,
        [Parameter(Mandatory = $true)][string]$StdoutLog,
        [Parameter(Mandatory = $true)][string]$StderrLog,
        [int]$MaxAttempts = 45,
        [int]$DelaySeconds = 2
    )

    $successes = 0

    for ($attempt = 0; $attempt -lt $MaxAttempts; $attempt += 1) {
        Start-Sleep -Seconds $DelaySeconds

        $ValidatorProcess.Refresh()
        if ($ValidatorProcess.HasExited) {
            throw (New-ValidatorFailureMessage `
                -RpcUrl $RpcUrl `
                -StdoutLog $StdoutLog `
                -StderrLog $StderrLog `
                -Prefix "Validator process exited before becoming ready.")
        }

        $commandSucceeded = $false
        try {
            & $SolanaExe -u $RpcUrl block-height 2>$null | Out-Null
            $commandSucceeded = ($LASTEXITCODE -eq 0)
        }
        catch {
            $commandSucceeded = $false
        }

        if ($commandSucceeded) {
            $successes += 1

            if ($successes -ge 3) {
                return
            }
        }
        else {
            $successes = 0
        }
    }

    throw (New-ValidatorFailureMessage `
        -RpcUrl $RpcUrl `
        -StdoutLog $StdoutLog `
        -StderrLog $StderrLog `
        -Prefix "WSL validator did not become ready in time.")
}

$repoRoot = Split-Path -Parent $PSScriptRoot
$validatorScript = Join-Path $PSScriptRoot "run_wsl_validator_foreground.sh"
$solanaBin = Join-Path $repoRoot "tools\\solana-install\\releases\\1.18.26\\solana-release\\bin"
$anchorExe = Resolve-Executable `
    -LocalPath (Join-Path $repoRoot "tools\\anchor.exe") `
    -CommandNames @("anchor.exe", "anchor")
$solanaExe = Resolve-Executable `
    -LocalPath (Join-Path $solanaBin "solana.exe") `
    -CommandNames @("solana.exe", "solana")
$solanaKeygenExe = Resolve-Executable `
    -LocalPath (Join-Path $solanaBin "solana-keygen.exe") `
    -CommandNames @("solana-keygen.exe", "solana-keygen")
$tsMocha = Join-Path $repoRoot "node_modules\\ts-mocha\\bin\\ts-mocha"
$tsConfig = Join-Path $repoRoot "tsconfig.json"

if ([string]::IsNullOrWhiteSpace($ArtifactsDir)) {
    $ArtifactsDir = Join-Path $repoRoot "target\\deploy"
}

if ([string]::IsNullOrWhiteSpace($WalletPath)) {
    $repoWalletPath = Join-Path $repoRoot "wallets\\localnet-admin.json"
    $defaultWalletPath = Join-Path $env:USERPROFILE ".config\\solana\\id.json"
    $WalletPath = if (Test-Path -LiteralPath $repoWalletPath) { $repoWalletPath } else { $defaultWalletPath }
}

$requiredPaths = @(
    $validatorScript,
    $ArtifactsDir,
    $WalletPath,
    $tsMocha,
    $tsConfig,
    $solanaExe,
    $solanaKeygenExe
)

if ($Build) {
    $requiredPaths += $anchorExe
}

foreach ($requiredPath in $requiredPaths) {
    if (-not (Test-Path -LiteralPath $requiredPath)) {
        throw "Required path not found: $requiredPath"
    }
}

$requiredPrograms = @(
    "resource_manager",
    "magic_token",
    "search",
    "item_nft",
    "crafting",
    "marketplace"
)

foreach ($programName in $requiredPrograms) {
    foreach ($suffix in @(".so", "-keypair.json")) {
        $programPath = Join-Path $ArtifactsDir "$programName$suffix"
        if (-not (Test-Path -LiteralPath $programPath)) {
            throw "Program artifact not found: $programPath"
        }
    }
}

foreach ($testFile in $TestFiles) {
    $testPath = Join-Path $repoRoot $testFile
    if (-not (Test-Path -LiteralPath $testPath)) {
        throw "Test file not found: $testFile"
    }
}

if (Test-Path -LiteralPath $solanaBin) {
    $env:PATH = "$solanaBin;$env:PATH"
}

if (-not $env:HOME) {
    $env:HOME = $env:USERPROFILE
}

if ($Build) {
    Push-Location $repoRoot
    try {
        & powershell.exe -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "build-local.ps1")
        Assert-LastExitCodeZero -Action "build-local"
    }
    finally {
        Pop-Location
    }
}

Assert-WslAvailable
Stop-StaleCossackValidators

$runtimeDir = Join-Path $env:TEMP ("cossack-wsl-run-" + [guid]::NewGuid().ToString("N"))
$runtimeArtifactsDir = Join-Path $runtimeDir "deploy"
$runtimeValidatorScript = Join-Path $runtimeDir "run_wsl_validator_foreground.sh"
$runtimeWalletPath = Join-Path $runtimeDir "localnet-admin.json"

New-Item -ItemType Directory -Force -Path $runtimeArtifactsDir | Out-Null
Copy-Item -LiteralPath $validatorScript -Destination $runtimeValidatorScript -Force
Copy-Item -LiteralPath $WalletPath -Destination $runtimeWalletPath -Force

foreach ($programName in $requiredPrograms) {
    foreach ($suffix in @(".so", "-keypair.json")) {
        $artifactFile = "$programName$suffix"
        Copy-Item `
            -LiteralPath (Join-Path $ArtifactsDir $artifactFile) `
            -Destination (Join-Path $runtimeArtifactsDir $artifactFile) `
            -Force
    }
}

$validatorScriptWsl = Convert-ToWslPath -WindowsPath $runtimeValidatorScript
$artifactsDirWsl = Convert-ToWslPath -WindowsPath $runtimeArtifactsDir
$walletPubkey = (& $solanaKeygenExe pubkey $runtimeWalletPath).Trim()
Assert-LastExitCodeZero -Action "solana-keygen pubkey"

Push-Location $repoRoot
try {
    for ($index = 0; $index -lt $TestFiles.Count; $index += 1) {
        $testFile = $TestFiles[$index]
        $suiteName = [System.IO.Path]::GetFileNameWithoutExtension($testFile)
        $preferredRpcPort = $BaseRpcPort + ($index * 2)
        $preferredFaucetPort = $preferredRpcPort + 1000
        $ports = Get-SuitePorts -PreferredRpcPort $preferredRpcPort -PreferredFaucetPort $preferredFaucetPort
        $rpcPort = $ports.RpcPort
        $faucetPort = $ports.FaucetPort
        $ledgerLinux = "/tmp/cossack-$suiteName-$([DateTimeOffset]::UtcNow.ToUnixTimeSeconds())"
        $logDir = Join-Path $env:TEMP ("cossack-wsl-$suiteName-" + [guid]::NewGuid().ToString("N"))

        New-Item -ItemType Directory -Force -Path $logDir | Out-Null

        $stdoutLog = Join-Path $logDir "validator.stdout.log"
        $stderrLog = Join-Path $logDir "validator.stderr.log"

        Write-Host "Running $testFile on http://127.0.0.1:$rpcPort"

        Stop-StaleCossackValidators

        $validatorProcess = Start-Process `
            -FilePath "wsl.exe" `
            -ArgumentList @(
                "bash",
                $validatorScriptWsl,
                $artifactsDirWsl,
                $ledgerLinux,
                $walletPubkey,
                "$rpcPort",
                "$faucetPort"
            ) `
            -RedirectStandardOutput $stdoutLog `
            -RedirectStandardError $stderrLog `
            -PassThru

        try {
            Wait-Validator `
                -RpcUrl "http://127.0.0.1:$rpcPort" `
                -SolanaExe $solanaExe `
                -ValidatorProcess $validatorProcess `
                -StdoutLog $stdoutLog `
                -StderrLog $stderrLog

            $env:ANCHOR_PROVIDER_URL = "http://127.0.0.1:$rpcPort"
            $env:ANCHOR_WALLET = $runtimeWalletPath

            & node $tsMocha -p $tsConfig -t 1000000 $testFile
            Assert-LastExitCodeZero -Action "test suite $testFile" -Details "Validator logs are stored in $logDir"
        }
        finally {
            if ($validatorProcess -and -not $validatorProcess.HasExited) {
                Stop-Process -Id $validatorProcess.Id -Force
            }

            Stop-StaleCossackValidators
            Start-Sleep -Seconds 1
        }
    }
}
finally {
    Pop-Location
    Stop-StaleCossackValidators

    if (Test-Path -LiteralPath $runtimeDir) {
        Remove-Item -LiteralPath $runtimeDir -Recurse -Force
    }
}
