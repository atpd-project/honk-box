#Requires -RunAsAdministrator
$ErrorActionPreference = "Stop"

$py = "C:\honk-test\python\python.exe"
$script = "C:\honk-test\ci\windows-tun-e2e.py"
$after = "C:\honk-test\after\honk-box.exe"
$before = "C:\honk-test\before\honk-box.exe"
$sb = (Get-ChildItem -Path "C:\honk-test\sing-box" -Recurse -Filter "sing-box.exe" | Select-Object -First 1).FullName

foreach ($f in @($py, $script, $after, $before, $sb, "C:\honk-test\after\wintun.dll", "C:\honk-test\before\wintun.dll")) {
    if (-not $f -or -not (Test-Path $f)) {
        Write-Error "Missing required file: $f"
        exit 1
    }
}

$proxyProcs = Get-Process -ErrorAction SilentlyContinue | Where-Object {
    $_.ProcessName -match "sing-box|clash|mihomo|honk-box|v2ray|xray|wireguard|tailscale"
}
if ($proxyProcs) {
    Write-Warning "Detected running proxy/VPN processes:"
    $proxyProcs | Select-Object ProcessName, Id | Format-Table -AutoSize
    $ans = Read-Host "Press Enter ONLY if you have closed them (or type 'y' to proceed anyway, 'n' to abort)"
    if ($ans -eq "n") { exit 1 }
}

Write-Host "=== Environment snapshot ===" -ForegroundColor Cyan
powercfg /getactivescheme
Write-Host "SHA256 before: $((Get-FileHash $before -Algorithm SHA256).Hash)"
Write-Host "SHA256 after : $((Get-FileHash $after -Algorithm SHA256).Hash)"

foreach ($n in 1, 2) {
    Write-Host ""
    Write-Host "=== Run $n of 2 (full 12 rounds) ===" -ForegroundColor Green
    & $py $script $after `
        --baseline-exe $before `
        --sing-box $sb --bench `
        --tun-ip 10.77.0.1 --peer-ip 10.77.0.2 `
        --md-out "C:\honk-test\result$n.md" `
        --json-out "C:\honk-test\result$n.json" 2>&1 | Tee-Object -FilePath "C:\honk-test\run$n.log"
    if ($LASTEXITCODE -ne 0) {
        Write-Warning "Run $n exited with code $LASTEXITCODE (partial output preserved in C:\honk-test\run$n.log)"
    }
}

Write-Host ""
Write-Host "=== All runs finished! ===" -ForegroundColor Green
Write-Host "You can now restart your local VPN / sing-box."
