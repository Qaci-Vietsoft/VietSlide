param(
    [string]$Executable = '',
    [string]$CliExecutable = (Join-Path $PSScriptRoot 'dist\VietSlide-CLI.exe'),
    [int]$BridgePort = 18787,
    [int]$ControlPort = 7979,
    [string]$Model = ''
)

$ErrorActionPreference = 'Stop'

if ([string]::IsNullOrWhiteSpace($Executable)) {
    $candidates = @(
        (Join-Path $PSScriptRoot 'dist\VietSlide.exe'),
        (Join-Path $PSScriptRoot 'dist\VietSlide-Demo-2026-12-14-v2\VietSlide-Demo.exe'),
        (Join-Path $PSScriptRoot 'dist\VietSlide-AI-Skills.exe')
    )
    $Executable = $candidates | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
}

if ([string]::IsNullOrWhiteSpace($Executable) -or -not (Test-Path -LiteralPath $Executable -PathType Leaf)) {
    throw "VietSlide executable not found. Pass -Executable <path>."
}
if (-not (Test-Path -LiteralPath $CliExecutable -PathType Leaf)) {
    throw "VietSlide CLI not found at: $CliExecutable"
}

$VenvPython = Join-Path $PSScriptRoot '.venv-antigravity\Scripts\python.exe'
$BridgeScript = Join-Path $PSScriptRoot 'tools\antigravity_bridge.py'
if (-not (Test-Path -LiteralPath $VenvPython -PathType Leaf)) {
    throw "Python venv not found at $VenvPython. Run pip install google-antigravity python-dotenv first."
}
if (-not (Test-Path -LiteralPath $BridgeScript -PathType Leaf)) {
    throw "Bridge script not found at $BridgeScript"
}

# Clean up any stale antigravity_bridge.py processes holding the bridge port so requests never hit an old cached token.
Get-CimInstance Win32_Process | Where-Object {
    $_.Name -like 'python*' -and $_.CommandLine -like '*antigravity_bridge.py*' -and $_.CommandLine -like "*--port*$BridgePort*"
} | ForEach-Object {
    Write-Host "[launcher] Stopping stale bridge PID $($_.ProcessId)"
    Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue
}
Start-Sleep -Milliseconds 300

# Let VietSlide create a fresh per-launch control token file in a private local folder.
$RuntimeDir = Join-Path $env:TEMP 'vietslide-antigravity'
New-Item -ItemType Directory -Force -Path $RuntimeDir | Out-Null
$TokenFile = Join-Path $RuntimeDir "control-token-$ControlPort.txt"
if (Test-Path -LiteralPath $TokenFile) {
    Remove-Item -LiteralPath $TokenFile -Force -ErrorAction SilentlyContinue
}

Write-Host "[launcher] Starting VietSlide: $Executable"
Write-Host "[launcher] Live control port: $ControlPort"
$appProc = Start-Process -FilePath $Executable -ArgumentList @(
    '--control', "$ControlPort",
    '--control-token-file', "$TokenFile"
) -WindowStyle Normal -PassThru

# Wait up to 15s for VietSlide control port to start listening.
$ready = $false
for ($i = 0; $i -lt 30; $i++) {
    if ($appProc.HasExited) {
        throw "VietSlide exited early with code $($appProc.ExitCode)."
    }
    try {
        $tcp = New-Object System.Net.Sockets.TcpClient
        $tcp.Connect('127.0.0.1', $ControlPort)
        $tcp.Close()
        $ready = $true
        break
    } catch {
        Start-Sleep -Milliseconds 500
    }
}
if (-not $ready) {
    Write-Host "[launcher] WARNING: VietSlide control port $ControlPort did not respond within 15s (still starting bridge)."
}

$bridgeArgs = @(
    $BridgeScript,
    '--port', "$BridgePort",
    '--control-port', "$ControlPort",
    '--control-token-file', "$TokenFile",
    '--cli', "$CliExecutable"
)
if (-not [string]::IsNullOrWhiteSpace($Model)) {
    $bridgeArgs += @('--model', $Model)
}

Write-Host ""
Write-Host "================================================================="
Write-Host " Antigravity Slide Designer Bridge is starting!"
Write-Host " In VietSlide AI Chat -> Settings (gear icon):"
Write-Host "   Provider     : Ollama"
Write-Host "   Provider URL : http://127.0.0.1:$BridgePort"
Write-Host "   Model        : antigravity-slide-designer"
Write-Host " Click 'Test connection' -> Save -> Chat to design slides live!"
Write-Host " Press Ctrl+C in this window to stop the bridge."
Write-Host "================================================================="
Write-Host ""

$LaunchTokenSnapshot = if (Test-Path -LiteralPath $TokenFile) { (Get-Content -LiteralPath $TokenFile -Raw -ErrorAction SilentlyContinue) } else { $null }
try {
    & $VenvPython @bridgeArgs
} finally {
    if ($LaunchTokenSnapshot -and (Test-Path -LiteralPath $TokenFile)) {
        $currentTok = Get-Content -LiteralPath $TokenFile -Raw -ErrorAction SilentlyContinue
        if ($currentTok -eq $LaunchTokenSnapshot) {
            Remove-Item -LiteralPath $TokenFile -Force -ErrorAction SilentlyContinue
        }
    }
}
