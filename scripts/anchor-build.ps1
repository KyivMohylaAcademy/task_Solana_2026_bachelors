$ErrorActionPreference = "Stop"

$env:HOME = $env:USERPROFILE
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

$targetDir = Join-Path $env:TEMP ("solana-anchor-build-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $targetDir -Force
$env:CARGO_TARGET_DIR = $targetDir

& (Join-Path $env:USERPROFILE ".cargo\bin\anchor.exe") build
if ($LASTEXITCODE -ne 0) {
  throw "anchor build failed with exit code $LASTEXITCODE."
}
