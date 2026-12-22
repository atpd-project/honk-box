#!/usr/bin/env bash
# Download prebuilt benchmark binaries into ./bins/ for local Windows + WSL2 benchmarking.
# Resolves the latest release tags dynamically via `gh api` when available, with pinned fallbacks.
set -euo pipefail

OUT_DIR="${1:-$(cd "$(dirname "$0")" && pwd)/bins}"
mkdir -p "$OUT_DIR"

echo "==> Target directory: $OUT_DIR"

# 1. honk-box.exe (Windows)
HONK_TAG="${HONK_TAG:-$(gh api repos/atpd-project/honk-box/releases --jq '.[0].tag_name' 2>/dev/null || echo 'v0.1.0-beta.20')}"
echo "==> Downloading honk-box.exe ($HONK_TAG)..."
mkdir -p "$OUT_DIR/honk"
gh release download "$HONK_TAG" -R atpd-project/honk-box -p 'honk-box-windows-x86_64.zip' -D "$OUT_DIR/honk" --clobber
unzip -qo "$OUT_DIR/honk/honk-box-windows-x86_64.zip" -d "$OUT_DIR/honk"
cp -f "$OUT_DIR/honk/honk-box.exe" "$OUT_DIR/honk-box.exe"

# 2. sing-box (Windows client + WSL2 Linux server)
SB_TAG="${SB_TAG:-$(gh api repos/reF1nd/sing-box-releases/releases --jq '[.[] | select(.prerelease == true)][0].tag_name' 2>/dev/null || echo 'v1.15.0-beta.2-reF1nd')}"
echo "==> Downloading sing-box Windows & Linux ($SB_TAG)..."
mkdir -p "$OUT_DIR/sb-win" "$OUT_DIR/sb-linux"
gh release download "$SB_TAG" -R reF1nd/sing-box-releases -p 'sing-box-*-windows-amd64.zip' -D "$OUT_DIR/sb-win" --clobber
unzip -qo "$OUT_DIR/sb-win"/sing-box-*-windows-amd64.zip -d "$OUT_DIR/sb-win"
find "$OUT_DIR/sb-win" -name 'sing-box.exe' -exec cp -f {} "$OUT_DIR/sing-box.exe" \;

gh release download "$SB_TAG" -R reF1nd/sing-box-releases -p 'sing-box-*-linux-amd64-glibc.tar.gz' -D "$OUT_DIR/sb-linux" --clobber
tar -xzf "$OUT_DIR/sb-linux"/sing-box-*-linux-amd64-glibc.tar.gz -C "$OUT_DIR/sb-linux"
find "$OUT_DIR/sb-linux" -type f -name 'sing-box' -exec cp -f {} "$OUT_DIR/sing-box" \;
chmod +x "$OUT_DIR/sing-box"

# 3. concord.exe (Windows)
CC_TAG="${CC_TAG:-$(gh api repos/concord-net/concord/releases --jq '.[0].tag_name' 2>/dev/null || echo 'v0.1.1+3')}"
echo "==> Downloading concord.exe ($CC_TAG)..."
mkdir -p "$OUT_DIR/concord"
gh release download "$CC_TAG" -R concord-net/concord -p 'concord-*-x86_64-pc-windows-msvc.exe' -D "$OUT_DIR/concord" --clobber
find "$OUT_DIR/concord" -name 'concord-*-x86_64-pc-windows-msvc.exe' -exec cp -f {} "$OUT_DIR/concord.exe" \;

echo "==> Ready:"
ls -lh "$OUT_DIR/honk-box.exe" "$OUT_DIR/sing-box.exe" "$OUT_DIR/sing-box" "$OUT_DIR/concord.exe"
