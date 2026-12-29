#!/usr/bin/env bash
# Exercise unified `honk-box` .deb build, metadata, install, upgrade migration,
# existing-config preservation, removal safety, and systemd alias creation.
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
repo_root=$(cd -- "$script_dir/../.." && pwd -P)

for tool in dpkg dpkg-deb; do
  command -v "$tool" >/dev/null 2>&1 || {
    echo "error: required tool '$tool' not found" >&2
    exit 1
  }
done

case "$(uname -m)" in
  x86_64|amd64)
    arch=x86_64
    deb_arch=amd64
    ;;
  aarch64|arm64)
    arch=aarch64
    deb_arch=arm64
    ;;
  *)
    arch=x86_64
    deb_arch=amd64
    ;;
esac

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

run_dpkg() {
  local root=$1
  shift
  if [[ "$(id -u)" -eq 0 ]]; then
    dpkg --root="$root" --log="$root/var/log/dpkg.log" --force-script-chrootless --force-architecture --force-depends "$@"
  elif command -v fakeroot >/dev/null 2>&1; then
    fakeroot dpkg --root="$root" --log="$root/var/log/dpkg.log" --force-script-chrootless --force-architecture --force-depends "$@"
  else
    dpkg --root="$root" --log="$root/var/log/dpkg.log" --force-not-root --force-script-chrootless --force-architecture --force-depends "$@"
  fi
}

init_root() {
  local root=$1
  mkdir -p \
    "$root/var/lib/dpkg/updates" \
    "$root/var/lib/dpkg/info" \
    "$root/var/lib/dpkg/triggers" \
    "$root/var/log" \
    "$root/etc/honk-box" \
    "$root/etc/systemd/system"
  : > "$root/var/lib/dpkg/status"
}

dummy_bin="$tmp/honk-box"
cat > "$dummy_bin" <<'EOF'
#!/bin/sh
echo "honk-box test stub"
EOF
chmod 0755 "$dummy_bin"

deb="$tmp/honk-box-linux-${arch}.deb"
bash "$repo_root/.github/ci/build-deb.sh" "$dummy_bin" "$arch" "$deb" "0.1.0-rc.1" >/dev/null

# Metadata & contents checks.
test "$(dpkg-deb -f "$deb" Package)" = "honk-box"
test "$(dpkg-deb -f "$deb" Architecture)" = "$deb_arch"
test "$(dpkg-deb -f "$deb" Version)" = "0.1.0~rc.1-1"
for field in Provides Replaces Conflicts; do
  field_val=$(dpkg-deb -f "$deb" "$field")
  grep -Eq '(^|[,[:space:]])honk-box-server([,[:space:]]|$)' <<<"$field_val"
done

contents=$(dpkg-deb --contents "$deb")
grep -q './usr/bin/honk-box' <<<"$contents"
grep -q './usr/lib/systemd/system/honk-box.service' <<<"$contents"
grep -q './usr/share/doc/honk-box/config.min.json' <<<"$contents"
! grep -q 'honk-box-server\.service' <<<"$contents"
! grep -q './etc/honk-box/config.json' <<<"$contents"

# Path 1: Fresh install populates /etc/honk-box/config.json from template.
root1="$tmp/root-fresh"
init_root "$root1"
run_dpkg "$root1" -i "$deb" >/dev/null

test -x "$root1/usr/bin/honk-box"
test -f "$root1/usr/lib/systemd/system/honk-box.service"
test -f "$root1/etc/honk-box/config.json"
cmp -s "$root1/etc/honk-box/config.json" "$repo_root/config.min.json"

# Path 4: Systemd unit contract and alias symlink.
unit="$root1/usr/lib/systemd/system/honk-box.service"
grep -qx 'Type=simple' "$unit"
grep -qx 'LimitMEMLOCK=infinity' "$unit"
grep -qx 'ExecStart=/usr/bin/honk-box -c /etc/honk-box/config.json' "$unit"
grep -qx 'Alias=honk-box-server.service' "$unit"

if command -v systemctl >/dev/null 2>&1; then
  systemctl enable --root="$root1" honk-box.service >/dev/null
  alias_link="$root1/etc/systemd/system/honk-box-server.service"
  test -L "$alias_link"
  alias_target=$(readlink "$alias_link")
  case "$alias_target" in
    /usr/lib/systemd/system/honk-box.service|*/usr/lib/systemd/system/honk-box.service) ;;
    *)
      echo "error: unexpected alias target '$alias_target'" >&2
      exit 1
      ;;
  esac
else
  echo "note: systemctl not available; skipped symlink enable check" >&2
fi

# Removal must never delete /etc/honk-box/config.json.
run_dpkg "$root1" --remove honk-box >/dev/null
test -f "$root1/etc/honk-box/config.json"
cmp -s "$root1/etc/honk-box/config.json" "$repo_root/config.min.json"

# Path 2: Upgrade from legacy honk-box-server deb migrates server.json -> config.json.
legacy_stage="$tmp/legacy-stage"
mkdir -p \
  "$legacy_stage/DEBIAN" \
  "$legacy_stage/usr/bin" \
  "$legacy_stage/usr/lib/systemd/system" \
  "$legacy_stage/etc/honk-box"
install -m 0755 "$dummy_bin" "$legacy_stage/usr/bin/honk-box"
cat > "$legacy_stage/usr/lib/systemd/system/honk-box-server.service" <<'EOF'
[Unit]
Description=Legacy honk-box-server test unit

[Service]
ExecStart=/usr/bin/honk-box -c /etc/honk-box/server.json

[Install]
WantedBy=multi-user.target
EOF
printf '{"default":"legacy-packaged"}\n' > "$legacy_stage/etc/honk-box/server.json"
cat > "$legacy_stage/DEBIAN/control" <<EOF
Package: honk-box-server
Version: 0.1.0-1
Section: net
Priority: optional
Architecture: ${deb_arch}
Maintainer: test <test@example.com>
Description: Mock legacy honk-box-server package
EOF
printf '/etc/honk-box/server.json\n' > "$legacy_stage/DEBIAN/conffiles"
cat > "$legacy_stage/DEBIAN/prerm" <<'EOF'
#!/bin/sh
set -e
exit 0
EOF
chmod 0755 "$legacy_stage/DEBIAN/prerm"
legacy_deb="$tmp/honk-box-server-linux-${arch}.deb"
dpkg-deb --build --root-owner-group "$legacy_stage" "$legacy_deb" >/dev/null

root2="$tmp/root-upgrade"
init_root "$root2"
run_dpkg "$root2" -i "$legacy_deb" >/dev/null
sentinel_legacy='{"sentinel":"legacy-server-upgrade-42"}'
printf '%s\n' "$sentinel_legacy" > "$root2/etc/honk-box/server.json"
chmod 0600 "$root2/etc/honk-box/server.json"

run_dpkg "$root2" --auto-deconfigure -i "$deb" >/dev/null
new_status=$(dpkg-query --admindir="$root2/var/lib/dpkg" -W -f='${Status}' honk-box)
test "$new_status" = "install ok installed"
old_status=$(dpkg-query --admindir="$root2/var/lib/dpkg" -W -f='${Status}' honk-box-server 2>/dev/null || true)
test "$old_status" != "install ok installed"
test ! -e "$root2/usr/lib/systemd/system/honk-box-server.service"
test -f "$root2/usr/lib/systemd/system/honk-box.service"
test "$(cat "$root2/etc/honk-box/config.json")" = "$sentinel_legacy"
test "$(cat "$root2/etc/honk-box/server.json")" = "$sentinel_legacy"
test "$(stat -c '%a' "$root2/etc/honk-box/config.json")" = "600"

# Path 3: Existing config.json and server.json are both preserved untouched.
root3="$tmp/root-existing"
init_root "$root3"
sentinel_a='{"sentinel":"keep-existing-config-A"}'
sentinel_b='{"sentinel":"keep-existing-server-B"}'
printf '%s\n' "$sentinel_a" > "$root3/etc/honk-box/config.json"
printf '%s\n' "$sentinel_b" > "$root3/etc/honk-box/server.json"

run_dpkg "$root3" -i "$deb" >/dev/null
test "$(cat "$root3/etc/honk-box/config.json")" = "$sentinel_a"
test "$(cat "$root3/etc/honk-box/server.json")" = "$sentinel_b"

run_dpkg "$root3" -i "$deb" >/dev/null
test "$(cat "$root3/etc/honk-box/config.json")" = "$sentinel_a"
test "$(cat "$root3/etc/honk-box/server.json")" = "$sentinel_b"

echo "deb package tests: ok"
