#requires -Version 7.0
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

Write-Host 'Building rog-process-freezer (release)...' -ForegroundColor Cyan
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host '[FAILED] cargo build failed.' -ForegroundColor Red
    exit $LASTEXITCODE
}

$exe = Join-Path $PSScriptRoot 'target\release\rog-process-freezer.exe'
$out = Join-Path $PSScriptRoot 'ROG_ProcessFreezer-rs.exe'
Copy-Item -LiteralPath $exe -Destination $out -Force

Write-Host "[SUCCESS] Generated: $out" -ForegroundColor Green
$sizeKb = [math]::Round((Get-Item -LiteralPath $out).Length / 1KB, 1)
Write-Host "Binary size: $sizeKb KB" -ForegroundColor Gray
