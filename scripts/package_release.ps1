param(
    [string]$Version = "v1.1",
    [string]$PrebuiltDll = ""
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$DistDir = Join-Path $RepoRoot "dist"
$StageDir = Join-Path $DistDir "stage_$Version"
$ZipPath = Join-Path $DistDir "GTA6-RO-$Version.zip"

if ($PrebuiltDll -and (Test-Path -LiteralPath $PrebuiltDll)) {
    $DllSrc = $PrebuiltDll
} else {
    Push-Location $RepoRoot
    try {
        cargo test --release
        if ($LASTEXITCODE -ne 0) { throw "cargo test --release failed" }
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
    } finally {
        Pop-Location
    }
    $DllSrc = Join-Path $RepoRoot "target\release\winmm.dll"
}

if (Test-Path -LiteralPath $StageDir) { Remove-Item -LiteralPath $StageDir -Recurse -Force }
if (Test-Path -LiteralPath $ZipPath) { Remove-Item -LiteralPath $ZipPath -Force }

New-Item -ItemType Directory -Force -Path `
    "$StageDir\LarpCity_MiniXS_VictoryBogdy", `
    "$StageDir\VODKA_si_VODKA-RDNA\mods", `
    "$StageDir\tr_yama", `
    "$StageDir\scripts" | Out-Null

Copy-Item -LiteralPath $DllSrc -Destination "$StageDir\LarpCity_MiniXS_VictoryBogdy\winmm.dll" -Force
Copy-Item -LiteralPath $DllSrc -Destination "$StageDir\VODKA_si_VODKA-RDNA\mods\gta6_ro.dll" -Force
Copy-Item -Path "$RepoRoot\tr_yama\[0-9][0-9]_*.tsv" -Destination "$StageDir\tr_yama\" -Force
Copy-Item -LiteralPath "$RepoRoot\tr_yama\tr_yama.ini" -Destination "$StageDir\tr_yama\tr_yama.ini" -Force
Copy-Item -LiteralPath "$RepoRoot\scripts\install.ps1" -Destination "$StageDir\scripts\install.ps1" -Force
Copy-Item -LiteralPath "$RepoRoot\INSTALEAZA.cmd" -Destination "$StageDir\INSTALEAZA.cmd" -Force
Copy-Item -LiteralPath "$RepoRoot\README.md" -Destination "$StageDir\README.md" -Force
Copy-Item -LiteralPath "$RepoRoot\LICENSE" -Destination "$StageDir\LICENSE" -Force

# Release sanity guard: ensure zero raw English dumps or internal scripts enter the release archive
$forbidden = Get-ChildItem -Path $StageDir -Recurse -File | Where-Object {
    $_.Name -match '^(dump_en|full_en)\.tsv$|\.py$|\.log$|\.json$'
}
if ($forbidden) {
    Remove-Item -LiteralPath $StageDir -Recurse -Force
    throw "Forbidden file(s) matched release hygiene guard: $($forbidden.FullName -join ', ')"
}

# Generate SHA256SUMS.txt
$hashLines = @()
Get-ChildItem -Path $StageDir -Recurse -File | Sort-Object FullName | ForEach-Object {
    $rel = $_.FullName.Substring($StageDir.Length + 1).Replace('\', '/')
    $h = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLower()
    $hashLines += "$h  $rel"
}
$hashLines | Set-Content -LiteralPath "$StageDir\SHA256SUMS.txt" -Encoding UTF8

Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -CompressionLevel Optimal
Remove-Item -LiteralPath $StageDir -Recurse -Force

$zipHash = (Get-FileHash -LiteralPath $ZipPath -Algorithm SHA256).Hash.ToLower()
$zipSizeMB = [math]::Round((Get-Item -LiteralPath $ZipPath).Length / 1MB, 2)
Write-Host "Built: $ZipPath ($zipSizeMB MB)"
Write-Host "SHA256: $zipHash"
