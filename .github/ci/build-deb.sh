#!/usr/bin/env bash
# Package static musl `honk-box` into a unified Debian `.deb` archive.
# Usage: build-deb.sh <honk-box-bin> <arch: x86_64|aarch64> <out-deb> [version]
set -euo pipefail

honk_bin=${1:?usage: build-deb.sh <honk-box-bin> <x86_64|aarch64> <out-deb> [version]}
arch=${2:?usage: build-deb.sh <honk-box-bin> <x86_64|aarch64> <out-deb> [version]}
out_deb=${3:?usage: build-deb.sh <honk-box-bin> <x86_64|aarch64> <out-deb> [version]}
raw_version=${4:-}

case "$arch" in
  x86_64) deb_arch=amd64 ;;
  aarch64) deb_arch=arm64 ;;
  *)
    echo "error: unsupported arch '$arch' (expected x86_64 or aarch64)" >&2
    exit 2
    ;;
esac

test -f "$honk_bin"

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
repo_root=$(cd -- "$script_dir/../.." && pwd -P)

if [[ -z "$raw_version" ]]; then
  if [[ "${GITHUB_REF:-}" == refs/tags/v* ]]; then
    raw_version=${GITHUB_REF#refs/tags/v}
  elif exact_tag=$(git -C "$repo_root" describe --tags --exact-match --match 'v*' 2>/dev/null); then
    raw_version=${exact_tag#v}
  else
    pkg_ver=$(awk '/^\[workspace\.package\]/{s=1;next} /^\[/{s=0} s && $1=="version"{gsub(/[" ]/,"",$3); print $3; exit}' "$repo_root/Cargo.toml")
    short_sha=$(git -C "$repo_root" rev-parse --short HEAD 2>/dev/null || echo "dev")
    raw_version="${pkg_ver:-0.1.0}+git${short_sha}"
  fi
fi
raw_version=${raw_version#v}
# Debian policy sorts prereleases below final releases using `~`.
deb_version=${raw_version//-/\~}

stage=$(mktemp -d)
chmod 0755 "$stage"
trap 'rm -rf "$stage"' EXIT

mkdir -p \
  "$stage/DEBIAN" \
  "$stage/usr/bin" \
  "$stage/usr/lib/systemd/system" \
  "$stage/etc/honk-box" \
  "$stage/usr/share/doc/honk-box"
chmod 0755 "$stage/etc/honk-box"

install -m 0755 "$honk_bin" "$stage/usr/bin/honk-box"
install -m 0644 "$repo_root/install/honk-box.service" "$stage/usr/lib/systemd/system/honk-box.service"
install -m 0644 "$repo_root/config.min.json" "$stage/usr/share/doc/honk-box/config.min.json"
install -m 0644 "$repo_root/README.md" "$stage/usr/share/doc/honk-box/README.md"
install -m 0644 "$repo_root/README.zh.md" "$stage/usr/share/doc/honk-box/README.zh.md"

cat > "$stage/usr/share/doc/honk-box/copyright" <<'EOF'
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: honk-box
Source: https://github.com/atpd-project/honk-box

Files: *
Copyright: 2026 glassyiris <honk@catmint.cc> and honk-box contributors
License: GPL-3.0-only
 On Debian systems, the full text of the GNU General Public License
 version 3 is in /usr/share/common-licenses/GPL-3.
EOF
chmod 0644 "$stage/usr/share/doc/honk-box/copyright"

installed_kb=$(du -sk "$stage" | awk '{print $1}')

cat > "$stage/DEBIAN/control" <<EOF
Package: honk-box
Version: ${deb_version}-1
Section: net
Priority: optional
Architecture: ${deb_arch}
Installed-Size: ${installed_kb}
Provides: honk-box-server
Replaces: honk-box-server
Conflicts: honk-box-server
Maintainer: atpd-project <https://github.com/atpd-project/honk-box>
Homepage: https://github.com/atpd-project/honk-box
Description: Unified honk-box transparent proxy and server
 Static musl honk-box binary (eBPF gateway + userspace server/client)
 built with the release-perf profile for Linux amd64 and arm64 hosts.
EOF
chmod 0644 "$stage/DEBIAN/control"

cat > "$stage/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e

root="${DPKG_ROOT:-}"

case "${1:-}" in
    configure)
        cfg_dir="${root}/etc/honk-box"
        cfg="${cfg_dir}/config.json"
        legacy_cfg="${cfg_dir}/server.json"
        template="${root}/usr/share/doc/honk-box/config.min.json"

        mkdir -p "$cfg_dir"
        if [ -e "$cfg" ] || [ -L "$cfg" ]; then
            if [ -e "$legacy_cfg" ] || [ -L "$legacy_cfg" ]; then
                echo "honk-box: keeping existing /etc/honk-box/config.json and leaving /etc/honk-box/server.json untouched." >&2
            fi
        elif [ -e "$legacy_cfg" ]; then
            cp -p "$legacy_cfg" "$cfg"
            echo "honk-box: migrated /etc/honk-box/server.json to /etc/honk-box/config.json (kept server.json as backup)." >&2
        elif [ -L "$legacy_cfg" ]; then
            echo "honk-box: warning: /etc/honk-box/server.json is a dangling symlink; leaving it untouched and installing default config.json." >&2
            if [ -f "$template" ]; then
                install -m 0644 "$template" "$cfg"
            fi
        elif [ -f "$template" ]; then
            install -m 0644 "$template" "$cfg"
        fi

        if [ -z "$root" ] && [ -d /run/systemd/system ]; then
            systemctl daemon-reload || true
            systemctl try-restart honk-box.service || true
        fi
        ;;
esac
EOF
chmod 0755 "$stage/DEBIAN/postinst"

cat > "$stage/DEBIAN/prerm" <<'EOF'
#!/bin/sh
set -e

case "${1:-}" in
    upgrade|failed-upgrade|deconfigure) exit 0 ;;
esac

if [ -z "${DPKG_ROOT:-}" ] && [ -d /run/systemd/system ]; then
    systemctl --no-reload disable --now honk-box.service || true
fi
EOF
chmod 0755 "$stage/DEBIAN/prerm"

cat > "$stage/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e

if [ -z "${DPKG_ROOT:-}" ] && [ -d /run/systemd/system ]; then
    systemctl daemon-reload || true
fi
EOF
chmod 0755 "$stage/DEBIAN/postrm"

mkdir -p "$(dirname "$out_deb")"
dpkg-deb --build --root-owner-group "$stage" "$out_deb"
dpkg-deb --info "$out_deb"
dpkg-deb --contents "$out_deb"
