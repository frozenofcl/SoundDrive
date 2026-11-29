param(
    [switch]$SkipCargoBuild
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot

try {
    if (-not $SkipCargoBuild) {
        cargo build --release --locked
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release failed with exit code $LASTEXITCODE"
        }
    }

    $cargoToml = Get-Content (Join-Path $repoRoot 'Cargo.toml') -Raw
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $version = $Matches[1]
    } else {
        throw "Could not determine package version from Cargo.toml"
    }

    $isccCandidates = @(
        (Get-Command iscc -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
    ) | Where-Object { $_ -and (Test-Path $_) }

    $iscc = $isccCandidates | Select-Object -First 1
    if (-not $iscc) {
        throw "Inno Setup compiler (ISCC.exe) not found. Install it via: winget install --id JRSoftware.InnoSetup -e"
    }

    New-Item -ItemType Directory -Force -Path (Join-Path $repoRoot 'dist') | Out-Null

    & $iscc "/DAppVersion=$version" (Join-Path $repoRoot 'installer\SoundDrive.iss')
    if ($LASTEXITCODE -ne 0) {
        throw "ISCC.exe failed with exit code $LASTEXITCODE"
    }

    $installerPath = Join-Path $repoRoot "dist\SoundDrive-Setup-$version-x64.exe"
    Write-Host "Built installer: $installerPath"
}
finally {
    Pop-Location
}
