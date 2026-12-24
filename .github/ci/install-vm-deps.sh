#!/usr/bin/env bash
# Install what the real-kernel test build and its guests need on an ubuntu-24.04 runner.
set -euo pipefail

packages=(
  busybox-static clang cmake coreutils file iproute2 iptables jq kbd kmod
  libbpf-dev libclang-dev libvirt-clients llvm mold ninja-build pkg-config python3-argcomplete
  python3-requests python3-venv qemu-kvm rsync udev util-linux virtiofsd zstd
)
echo 'debconf debconf/frontend select Noninteractive' | sudo debconf-set-selections
sudo grep -lE 'dl\.google\.com|packages\.microsoft\.com' /etc/apt/sources.list.d/* | xargs -r sudo rm -f || true
sudo apt-get -o Acquire::Retries=5 update
# A mirror connection can crawl without ever failing. Drop it after three minutes and connect
# again; apt keeps finished and partial files. The install below has no limit of its own.
for _ in 1 2 3; do
  if sudo timeout 180 apt-get -o Acquire::Retries=5 install --yes --no-install-recommends \
    --download-only "${packages[@]}"; then
    break
  fi
done
sudo apt-get -o Acquire::Retries=5 install --yes --no-install-recommends "${packages[@]}"
