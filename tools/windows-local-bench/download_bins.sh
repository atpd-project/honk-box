#!/usr/bin/env bash
# Download prebuilt benchmark binaries into ./bins/ for local Windows + WSL2 benchmarking.
# Resolves the latest release tags dynamically via `gh api` when available, with pinned fallbacks.
set -euo pipefail

OUT_DIR="${1:-$(cd "$(dirname "$0")" && pwd)/bins}"
mkdir -p "$OUT_DIR"

echo "==> Target directory: $OUT_DIR"

# 1. honk-box.exe (Windows) — from CI build.yml artifact (preferred) or explicit HONK_TAG release
mkdir -p "$OUT_DIR/honk"
if [[ -n "${HONK_TAG:-}" ]]; then
  echo "==> Downloading honk-box.exe from release tag $HONK_TAG..."
  gh release download "$HONK_TAG" -R atpd-project/honk-box -p 'honk-box-windows-x86_64.zip' -D "$OUT_DIR/honk" --clobber
else
  HONK_BRANCH="${HONK_BRANCH:-testing}"
  HONK_RUN_ID="${HONK_RUN_ID:-$(gh run list -R atpd-project/honk-box --workflow build.yml --branch "$HONK_BRANCH" --status success --limit 1 --json databaseId --jq '.[0].databaseId // empty')}"
  if [[ -z "$HONK_RUN_ID" ]]; then
    echo "ERROR: no successful build.yml run found for branch '$HONK_BRANCH'." >&2
    echo "Trigger one first: gh workflow run build.yml -R atpd-project/honk-box --ref $HONK_BRANCH" >&2
    exit 1
  fi
  echo "==> Downloading honk-box-windows-x86_64 artifact from build.yml run $HONK_RUN_ID ($HONK_BRANCH)..."
  gh run download "$HONK_RUN_ID" -R atpd-project/honk-box -n 'honk-box-windows-x86_64' -D "$OUT_DIR/honk"
fi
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
