param(
    [string]$ExePath = "target\release\lutio-media.exe"
)

if (-not (Test-Path $ExePath)) {
    Write-Error "Executable not found: $ExePath. Build release binary first via 'npm run tauri:build'."
    exit 1
}

$sw = [System.Diagnostics.Stopwatch]::StartNew()
$proc = Start-Process -FilePath $ExePath -PassThru

$ready = $false
while ($sw.Elapsed.TotalSeconds -lt 15) {
    $proc.Refresh()
    if ($proc.MainWindowHandle -ne 0) {
        $ready = $true
        break
    }
    Start-Sleep -Milliseconds 50
}
$sw.Stop()

Start-Sleep -Seconds 2
$proc.Refresh()
$idleMemMB = [Math]::Round($proc.WorkingSet64 / 1MB, 2)
$exeSizeMB = [Math]::Round((Get-Item $ExePath).Length / 1MB, 2)

Write-Host "=== Luti'O Media Windows Measurement ==="
Write-Host "Binary Size (MB):        $exeSizeMB"
Write-Host "Window Ready (ms):       $([Math]::Round($sw.Elapsed.TotalMilliseconds, 1)) (ready=$ready)"
Write-Host "Idle WorkingSet64 (MB):  $idleMemMB"
Write-Host "Note: Measure WebView2 child processes separately in Task Manager for total tree RAM."

Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
