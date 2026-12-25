#!/usr/bin/env bash
# The release page must name every file release.yml publishes, and no other package or archive.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.."
version=$(sed -nE 's/^## \[([0-9][^]]*)\] - .*/\1/p' CHANGELOG.md | sed -n 1p)
test -n "$version"

names() { grep -oE 'honk-[a-z0-9_-]+\.(tar\.gz|zip|deb)' | sort -u; }
published=$(names < .github/workflows/release.yml)
described=$(python3 .github/ci/render-release-body.py "v$version" | sed '/^---$/,$d' | names)
test -n "$published"
diff <(printf '%s\n' "$published") <(printf '%s\n' "$described")
echo "release body names: ok"
