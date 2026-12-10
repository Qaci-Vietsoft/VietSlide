param(
    [string]$Executable = (Join-Path $PSScriptRoot 'dist/VietSlide-Day2-Day3.exe')
)
$ErrorActionPreference = 'Stop'
if (-not (Test-Path -LiteralPath $Executable -PathType Leaf)) {
    throw "Chua co ban build: $Executable"
}
if (Get-Process -Name 'VietSlide','VietSlide-Updated','VietSlide-Day2-Day3','deckcraft' -ErrorAction SilentlyContinue) {
    throw 'Hay luu va dong cua so VietSlide dang mo truoc, de phien moi nhan API key.'
}
$taskOldKey = [Environment]::GetEnvironmentVariable('GEMINI_API_KEY', 'Process')
$taskSecureKey = $null
try {
    if ([string]::IsNullOrWhiteSpace($taskOldKey)) {
        $taskSecureKey = Read-Host 'Nhap Gemini API key (an ky tu, khong luu ra file)' -AsSecureString
        $taskSessionKey = [System.Net.NetworkCredential]::new('', $taskSecureKey).Password
        if ([string]::IsNullOrWhiteSpace($taskSessionKey)) { throw 'API key khong duoc de trong.' }
        [Environment]::SetEnvironmentVariable('GEMINI_API_KEY', $taskSessionKey, 'Process')
        $taskSessionKey = $null
    }
    # Interactive product window: the user needs to see and operate it.
    Start-Process -FilePath $Executable
    Write-Host 'Trong VietSlide: Trang dau > AI Gemini. Kiem tra model va cho phep gui noi dung truoc khi Tao ban nhap.'
} finally {
    [Environment]::SetEnvironmentVariable('GEMINI_API_KEY', $taskOldKey, 'Process')
    if ($null -ne $taskSecureKey) { $taskSecureKey.Dispose() }
}
