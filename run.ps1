$ErrorActionPreference = "Stop"

$exe = Join-Path $PSScriptRoot "target\release\onda.exe"
if (-not (Test-Path $exe)) {
    Write-Host "Building Onda (release)..."
    Push-Location $PSScriptRoot
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release failed with exit code $LASTEXITCODE"
        }
    } finally {
        Pop-Location
    }
}

Start-Process -FilePath $exe
