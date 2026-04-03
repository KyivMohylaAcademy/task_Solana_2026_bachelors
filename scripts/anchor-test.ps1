$ErrorActionPreference = "Stop"

$env:HOME = $env:USERPROFILE
$gitBashPath = "C:\Program Files\Git\bin"
if (Test-Path (Join-Path $gitBashPath "bash.exe")) {
  $env:PATH = "$gitBashPath;$env:USERPROFILE\.cargo\bin;$env:PATH"
} else {
  $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
}

$targetDir = Join-Path $env:TEMP ("solana-anchor-test-" + [Guid]::NewGuid().ToString("N"))
$null = New-Item -ItemType Directory -Path $targetDir -Force
$env:CARGO_TARGET_DIR = $targetDir

& (Join-Path $env:USERPROFILE ".cargo\bin\anchor.exe") test
if ($LASTEXITCODE -ne 0) {
  throw "anchor test failed with exit code $LASTEXITCODE."
}
