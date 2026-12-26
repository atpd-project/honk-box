# Downloads and verifies the signed drivers that honk-box.exe embeds, and names them to its build
# script through the job's environment.
$ErrorActionPreference = "Stop"

function Get-Verified([string]$Url, [string]$Sha256, [string]$Name) {
  $zip = "$env:RUNNER_TEMP\$Name.zip"
  $dst = "$env:RUNNER_TEMP\$Name"
  Invoke-WebRequest -Uri $Url -OutFile $zip
  $hash = (Get-FileHash -Path $zip -Algorithm SHA256).Hash.ToLower()
  if ($hash -ne $Sha256) { throw "$Name.zip SHA-256 mismatch: got $hash, expected $Sha256" }
  Expand-Archive -Path $zip -DestinationPath $dst -Force
  $dst
}

function Export-Path([string]$Variable, [string]$Path) {
  if (!(Test-Path $Path)) { throw "$Path not found" }
  "$Variable=$Path" | Out-File -FilePath $env:GITHUB_ENV -Encoding utf8 -Append
}

$wintun = Get-Verified "https://www.wintun.net/builds/wintun-0.14.1.zip" `
  "07c256185d6ee3652e09fa55c0b673e2624b565e02c4b9091c79ca7d2f24ef51" "wintun"
Export-Path "HONK_WINTUN_DLL" "$wintun\wintun\bin\amd64\wintun.dll"

$windivert = Get-Verified "https://github.com/basil00/WinDivert/releases/download/v2.2.2/WinDivert-2.2.2-A.zip" `
  "63cb41763bb4b20f600b6de04e991a9c2be73279e317d4d82f237b150c5f3f15" "windivert"
Export-Path "HONK_WINDIVERT_SYS" "$windivert\WinDivert-2.2.2-A\x64\WinDivert64.sys"
Export-Path "WINDIVERT_LICENSE" "$windivert\WinDivert-2.2.2-A\LICENSE"
