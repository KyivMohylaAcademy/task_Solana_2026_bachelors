$ErrorActionPreference = "Stop"

param(
  [string]$Cluster = "devnet",
  [switch]$SkipBuild
)

$env:HOME = $env:USERPROFILE
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

if (-not $SkipBuild) {
  & (Join-Path $PSScriptRoot "anchor-build.ps1")
}

& (Join-Path $PSScriptRoot "sync-sbf-artifacts.ps1")

& (Join-Path $env:USERPROFILE ".cargo\bin\anchor.exe") deploy --provider.cluster $Cluster
if ($LASTEXITCODE -ne 0) {
  throw "anchor deploy failed with exit code $LASTEXITCODE."
}
