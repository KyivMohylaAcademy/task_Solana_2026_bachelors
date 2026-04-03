$ErrorActionPreference = "Stop"

$env:HOME = $env:USERPROFILE
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

$providerUrl = "http://127.0.0.1:8899"
$wallet = Join-Path $env:USERPROFILE ".config\solana\id.json"
$ledger = Join-Path $env:TEMP "solana-game-ledger"
$stdoutLog = Join-Path $env:TEMP "solana-game-validator.out.log"
$stderrLog = Join-Path $env:TEMP "solana-game-validator.err.log"
$originalCargoTargetDir = $env:CARGO_TARGET_DIR
$programs = @(
  "resource_manager",
  "item_nft",
  "crafting",
  "search",
  "marketplace",
  "magic_token"
)

if (Test-Path $ledger) {
  cmd /c "rmdir /s /q `"$ledger`"" | Out-Null
}

foreach ($log in @($stdoutLog, $stderrLog)) {
  if (Test-Path $log) {
    Remove-Item -Force $log
  }
}

$startInfo = New-Object System.Diagnostics.ProcessStartInfo
$startInfo.FileName = Join-Path $env:USERPROFILE ".cargo\bin\solana-test-validator.exe"
$startInfo.Arguments = @(
  "--ledger `"$ledger`""
  "--rpc-port 8899"
  "--faucet-port 9901"
  "--reset"
  "--bind-address 127.0.0.1"
  "--url mainnet-beta"
  "--clone-upgradeable-program metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
) -join " "
$startInfo.UseShellExecute = $false
$startInfo.RedirectStandardOutput = $true
$startInfo.RedirectStandardError = $true

$validator = New-Object System.Diagnostics.Process
$validator.StartInfo = $startInfo
$null = $validator.Start()

$stdoutFile = [System.IO.File]::Open($stdoutLog, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write, [System.IO.FileShare]::ReadWrite)
$stderrFile = [System.IO.File]::Open($stderrLog, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write, [System.IO.FileShare]::ReadWrite)
$stdoutCopy = $validator.StandardOutput.BaseStream.CopyToAsync($stdoutFile)
$stderrCopy = $validator.StandardError.BaseStream.CopyToAsync($stderrFile)

try {
  if ($env:SKIP_PROGRAM_BUILDS -ne "1") {
    foreach ($program in $programs) {
      $rootKeypair = Join-Path $PWD "target\deploy\$program-keypair.json"
      $programTargetDir = Join-Path $PWD ".program-targets\$program"
      $programDeployDir = Join-Path $programTargetDir "deploy"
      $programKeypair = Join-Path $programDeployDir "$program-keypair.json"

      New-Item -ItemType Directory -Path $programDeployDir -Force | Out-Null
      if (Test-Path $rootKeypair) {
        Copy-Item -Force $rootKeypair $programKeypair
      }

      $env:CARGO_TARGET_DIR = $programTargetDir
      & (Join-Path $env:USERPROFILE ".cargo\bin\anchor.exe") build -p $program
      if ($LASTEXITCODE -ne 0) {
        throw "anchor build -p $program failed with exit code $LASTEXITCODE."
      }
    }

    $env:CARGO_TARGET_DIR = $originalCargoTargetDir
  }

  & (Join-Path $PSScriptRoot "sync-sbf-artifacts.ps1")

  $ready = $false
  for ($attempt = 0; $attempt -lt 360; $attempt++) {
    if ($validator.HasExited) {
      throw "Validator exited early with code $($validator.ExitCode)."
    }

    try {
      $response = Invoke-RestMethod `
        -Uri $providerUrl `
        -Method Post `
        -ContentType "application/json" `
        -Body '{"jsonrpc":"2.0","id":1,"method":"getBlockHeight"}' `
        -TimeoutSec 5
      if ($null -ne $response.result) {
        $ready = $true
        break
      }
    }
    catch {}

    Start-Sleep -Seconds 1
  }

  if (-not $ready) {
    throw "Validator did not become ready in time."
  }

  & (Join-Path $env:USERPROFILE ".cargo\bin\anchor.exe") deploy --provider.cluster $providerUrl
  if ($LASTEXITCODE -ne 0) {
    throw "anchor deploy failed with exit code $LASTEXITCODE."
  }

  $env:ANCHOR_PROVIDER_URL = $providerUrl
  $env:ANCHOR_WALLET = $wallet
  npm run test:mocha
  if ($LASTEXITCODE -ne 0) {
    throw "Tests failed with exit code $LASTEXITCODE."
  }
}
catch {
  Write-Host $_.Exception.Message

  if (Test-Path $stdoutLog) {
    Write-Host "--- validator stdout tail ---"
    Get-Content $stdoutLog -Tail 120
  }

  if (Test-Path $stderrLog) {
    Write-Host "--- validator stderr tail ---"
    Get-Content $stderrLog -Tail 120
  }

  throw
}
finally {
  $env:CARGO_TARGET_DIR = $originalCargoTargetDir
  $stdoutFile.Dispose()
  $stderrFile.Dispose()

  if (-not $validator.HasExited) {
    $validator.Kill()
    $validator.WaitForExit()
  }
}
