$ErrorActionPreference = "Stop"

$programs = @(
  "resource_manager",
  "item_nft",
  "crafting",
  "search",
  "marketplace",
  "magic_token"
)

foreach ($program in $programs) {
  $perProgramSource = Join-Path $PWD ".program-targets\$program\deploy\$program.so"
  $legacyProgramSource = Join-Path $PWD "programs\$program\target\deploy\$program.so"
  $workspaceSource = Join-Path $PWD "target\sbpf-solana-solana\release\$program.so"
  $destination = Join-Path $PWD "target\deploy\$program.so"
  if (Test-Path $perProgramSource) {
    Copy-Item -Force $perProgramSource $destination
    continue
  }

  if (Test-Path $legacyProgramSource) {
    Copy-Item -Force $legacyProgramSource $destination
    continue
  }

  Copy-Item -Force $workspaceSource $destination
}
