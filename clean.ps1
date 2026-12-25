$ErrorActionPreference = "SilentlyContinue"
$target = Join-Path $PSScriptRoot "target"

if (Test-Path $target) {
    $bytes = (Get-ChildItem -Path $target -Recurse -File -Force | Measure-Object -Property Length -Sum).Sum
    $gb = [math]::Round($bytes / 1GB, 2)
    Remove-Item -Recurse -Force $target
    Write-Host "Cleaned target\ — freed $gb GB." -ForegroundColor Green
} else {
    Write-Host "target\ is already clean (0 GB)." -ForegroundColor Yellow
}
