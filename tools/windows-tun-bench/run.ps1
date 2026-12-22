# Compares AnyTLS clients in TUN and proxy mode against -Server HOST
# (linux_server.py), or a local server when omitted.
# Creates a temporary TUN adapter for 10.213.77.0/24; the default route is untouched.
# Needs: Administrator, gh (logged in), python 3, and openssl (Git for Windows has one).
param([string]$Server = "")
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
if (-not (Get-Command openssl -ErrorAction SilentlyContinue)) { $env:PATH += ";C:\Program Files\Git\usr\bin" }
$work = Join-Path ([IO.Path]::GetTempPath()) "honk-ab-$([guid]::NewGuid().ToString('N'))"
$bins = Join-Path $work "bins"
New-Item -ItemType Directory -Force $bins | Out-Null
foreach ($v in "base", "mt1") {
  gh run download 50925333040 -R atpd-project/honk-box -n "bin-$v" -D $bins
  if ($LASTEXITCODE -ne 0) { throw "download of $v failed" }
}
$tag = gh api repos/reF1nd/sing-box-releases/releases --jq '[.[] | select(.prerelease == true)][0].tag_name'
gh release download $tag -R reF1nd/sing-box-releases -p "sing-box-*-windows-amd64.zip" -D $work
if ($LASTEXITCODE -ne 0) { throw "sing-box download failed" }
Expand-Archive (Get-ChildItem $work -Filter "*.zip")[0].FullName $work
$sb = (Get-ChildItem $work -Recurse -Filter sing-box.exe)[0].FullName
$zip = Join-Path $work "wintun-dl.zip"
Invoke-WebRequest -UseBasicParsing "https://www.wintun.net/builds/wintun-0.14.1.zip" -OutFile $zip
if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne "07c256185d6ee3652e09fa55c0b673e2624b565e02c4b9091c79ca7d2f24ef51") { throw "wintun hash mismatch" }
Expand-Archive $zip (Join-Path $work "wintun")
foreach ($dir in $bins, (Split-Path $sb)) { Copy-Item (Join-Path $work "wintun\wintun\bin\amd64\wintun.dll") $dir }
$abArgs = @($bins, $sb)
if ($Server) { $abArgs += $Server }
python tun_proxy_ab.py @abArgs
if ($LASTEXITCODE -ne 0) { throw "measurement failed" }
Write-Host "Results: $(Resolve-Path results\ab.md)"
