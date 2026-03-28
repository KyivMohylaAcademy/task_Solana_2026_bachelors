$ErrorActionPreference = "Stop"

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

$repoRoot = Split-Path -Parent $PSScriptRoot
$solanaBin = Join-Path $repoRoot "tools\\solana-install\\releases\\1.18.26\\solana-release\\bin"
$anchorExe = Resolve-Executable `
    -LocalPath (Join-Path $repoRoot "tools\\anchor.exe") `
    -CommandNames @("anchor.exe", "anchor")

if (Test-Path -LiteralPath $solanaBin) {
    $env:PATH = "$solanaBin;$env:PATH"
}

if (-not $env:HOME) {
    $env:HOME = $env:USERPROFILE
}

Push-Location $repoRoot
try {
    & $anchorExe build -- --features testing -- --locked
    if ($LASTEXITCODE -ne 0) {
        throw "anchor build failed with exit code $LASTEXITCODE"
    }
}
finally {
    Pop-Location
}
