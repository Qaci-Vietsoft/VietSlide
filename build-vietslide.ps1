param(
    [string]$TargetDir = (Join-Path $PSScriptRoot 'build/deckcraft'),
    [switch]$BuildOnly
)
$ErrorActionPreference = 'Stop'
$sourceDir = Join-Path $PSScriptRoot 'deckcraft-base'
$cargoExe = Join-Path $env:USERPROFILE '.cargo/bin/cargo.exe'
if (-not (Test-Path -LiteralPath $cargoExe)) { $cargoExe = 'cargo' }
$previousTargetDir = $env:CARGO_TARGET_DIR
$resolvedTargetDir = [System.IO.Path]::GetFullPath($TargetDir)
Push-Location -LiteralPath $sourceDir
try {
    $env:CARGO_TARGET_DIR = $resolvedTargetDir
    & $cargoExe build --release --locked -p deckcraft
    if ($LASTEXITCODE -ne 0) { throw "VietSlide base build failed ($LASTEXITCODE)." }
    if (-not $BuildOnly) {
        $outputDir = Join-Path $PSScriptRoot 'dist'
        New-Item -ItemType Directory -Path $outputDir -Force | Out-Null
        Copy-Item -LiteralPath (Join-Path $env:CARGO_TARGET_DIR 'release/deckcraft.exe') -Destination (Join-Path $outputDir 'VietSlide.exe')
        foreach ($name in @('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE', 'ATTRIBUTION.md', 'VIETSLIDE_FORK.md')) {
            $file = Join-Path $sourceDir $name
            if (Test-Path -LiteralPath $file) { Copy-Item -LiteralPath $file -Destination $outputDir }
        }
        Copy-Item -LiteralPath (Join-Path $sourceDir 'licenses') -Destination $outputDir -Recurse -Force
        $dictsDir = Join-Path $sourceDir 'assets\dictionaries'
        if (Test-Path -LiteralPath $dictsDir) {
            Copy-Item -LiteralPath $dictsDir -Destination $outputDir -Recurse -Force
        }
        $aiGuide = Join-Path $PSScriptRoot 'docs\CONNECT_ANY_AI_AGENT.md'
        if (Test-Path -LiteralPath $aiGuide) {
            Copy-Item -LiteralPath $aiGuide -Destination (Join-Path $outputDir 'HUONG_DAN_KET_NOI_AI.md') -Force
        }
        Write-Host "Built: $outputDir/VietSlide.exe"
    }
} finally {
    Pop-Location
    $env:CARGO_TARGET_DIR = $previousTargetDir
}
