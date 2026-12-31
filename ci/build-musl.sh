#!/usr/bin/env bash
# Build static musl release binaries natively inside the Alpine 3.24 builder image.
#
# Usage:
#   ci/build-musl.sh honk-core [--no-default-features] [--features ...] [cargo build args...]
#   ci/build-musl.sh honk-tool [cargo build args...]
#
# Environment overrides:
#   HONK_CARGO_PROFILE         Cargo profile to build (default: release; supported: release, release-perf)
#   HONK_CONTAINER_ENGINE      Container CLI to use (default: docker, fallback: podman)
#   HONK_MUSL_BUILDER_IMAGE    Prebuilt builder image tag (default: auto-built from ci/musl-builder.Dockerfile)
#   HONK_SCCACHE=1             Route rustc through pinned sccache (GHA cache backend)
set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: ci/build-musl.sh honk-box [cargo build args...]
EOF
  exit 2
}

(( $# >= 1 )) || usage
pkg=$1
shift

case "$pkg" in
  honk-box) bin_name="$pkg" ;;
  -h|--help) usage ;;
  *) echo "error: unsupported package '$pkg' (expected honk-box)" >&2; usage ;;
esac

repo_root=$(cd "$(dirname "$0")/.." && pwd -P)

case "$(uname -m)" in
  x86_64)
    target=x86_64-unknown-linux-musl
    docker_arch=amd64
    target_env_key=X86_64_UNKNOWN_LINUX_MUSL
    ;;
  aarch64|arm64)
    target=aarch64-unknown-linux-musl
    docker_arch=arm64
    target_env_key=AARCH64_UNKNOWN_LINUX_MUSL
    ;;
  *)
    echo "error: unsupported host architecture '$(uname -m)' (expected x86_64 or aarch64)" >&2
    exit 2
    ;;
esac

cargo_profile="${HONK_CARGO_PROFILE:-release}"
case "$cargo_profile" in
  release|release-perf) ;;
  *)
    echo "error: unsupported HONK_CARGO_PROFILE '$cargo_profile' (expected release or release-perf)" >&2
    exit 2
    ;;
esac

if [[ -n "${HONK_CONTAINER_ENGINE:-}" ]]; then
  engine=$HONK_CONTAINER_ENGINE
  if ! command -v "$engine" >/dev/null 2>&1; then
    echo "error: HONK_CONTAINER_ENGINE='$engine' not found in PATH" >&2
    exit 2
  fi
elif command -v docker >/dev/null 2>&1; then
  engine=docker
elif command -v podman >/dev/null 2>&1; then
  engine=podman
else
  echo "error: neither docker nor podman found in PATH (set HONK_CONTAINER_ENGINE to override)" >&2
  exit 2
fi

# Collect feature flags and reject conflicting --target overrides.
all_features=""
expect_features=0
expect_target=0
for arg in "$@"; do
  if (( expect_features )); then
    all_features="${all_features},${arg}"
    expect_features=0
    continue
  fi
  if (( expect_target )); then
    if [[ "$arg" != "$target" ]]; then
      echo "error: native Alpine builder only targets host arch '$target' (got '--target $arg')" >&2
      exit 2
    fi
    expect_target=0
    continue
  fi
  case "$arg" in
    --features|-F) expect_features=1 ;;
    --features=*) all_features="${all_features},${arg#--features=}" ;;
    -F*) all_features="${all_features},${arg#-F}" ;;
    --target) expect_target=1 ;;
    --target=*)
      if [[ "${arg#--target=}" != "$target" ]]; then
        echo "error: native Alpine builder only targets host arch '$target' (got '$arg')" >&2
        exit 2
      fi
      ;;
  esac
done
all_features=$(printf '%s' "$all_features" | tr ' ' ',')

has_feature() {
  [[ ",${all_features}," == *",$1,"* ]]
}

# Pre-flight: eBPF object freshness, BTF presence, and exact toolchain pin.
if [[ "$pkg" == "honk-box" ]] && has_feature ebpf; then
  ebpf_crate="$repo_root/crates/honk-ebpf"
  ebpf_obj="$ebpf_crate/target/bpfel-unknown-none/release/honk-ebpf"
  ebpf_tc="${ebpf_obj}.toolchain"
  ebpf_channel=$(sed -n 's/^channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$ebpf_crate/rust-toolchain.toml")
  if [[ -z "$ebpf_channel" ]]; then
    echo "error: failed to parse channel from crates/honk-ebpf/rust-toolchain.toml" >&2
    exit 1
  fi
  if [[ ! -f "$ebpf_obj" ]]; then
    echo "error: missing eBPF object at $ebpf_obj (run 'just build-ebpf' first)" >&2
    exit 1
  fi
  if command -v readelf >/dev/null 2>&1; then
    if ! grep -q '\.BTF' <<<"$(readelf -S "$ebpf_obj")"; then
      echo "error: eBPF object at $ebpf_obj has no .BTF section (run 'just build-ebpf')" >&2
      exit 1
    fi
  fi
  if [[ ! -f "$ebpf_tc" ]] || ! cmp -s "$ebpf_tc" <(printf '%s' "$ebpf_channel"); then
    echo "error: $ebpf_tc is missing or does not exactly match '$ebpf_channel' (run 'just build-ebpf')" >&2
    exit 1
  fi
  stale_src=$(find "$ebpf_crate/src" "$repo_root/crates/honk-ebpf-common/src" "$ebpf_crate/rust-toolchain.toml" \
    -type f -newer "$ebpf_obj" -print -quit)
  if [[ -n "$stale_src" ]]; then
    echo "error: eBPF object $ebpf_obj is older than $stale_src (run 'just build-ebpf')" >&2
    exit 1
  fi
  if [[ "$repo_root/crates/honk-core/build.rs" -nt "$ebpf_tc" ]]; then
    echo "error: $ebpf_tc is older than crates/honk-core/build.rs (run 'just build-ebpf')" >&2
    exit 1
  fi
fi

# Resolve Git metadata and external worktree gitdir mounts before entering the container.
host_rev=""
expected_version=""
git_mounts=()
if git -C "$repo_root" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  host_rev=$(git -C "$repo_root" rev-parse --short=12 HEAD)
  if [[ "${GITHUB_REF:-}" == refs/tags/* && -n "${GITHUB_REF#refs/tags/}" ]]; then
    tag="${GITHUB_REF#refs/tags/}"
    expected_version="${tag#v}"
  elif exact_tag=$(git -C "$repo_root" describe --tags --exact-match --match 'v*' 2>/dev/null); then
    expected_version="${exact_tag#v}"
  else
    short_commit=$(git -C "$repo_root" rev-parse --short HEAD)
    if nearest_tag=$(git -C "$repo_root" describe --tags --abbrev=0 --match 'v*' 2>/dev/null); then
      expected_version="${nearest_tag#v}-${short_commit}"
    else
      pkg_version=$(awk '/^\[workspace\.package\]/{s=1;next} /^\[/{s=0} s && $1=="version"{gsub(/[" ]/,"",$3); print $3; exit}' "$repo_root/Cargo.toml")
      expected_version="${pkg_version}-${short_commit}"
    fi
  fi
  git_common_dir=$(git -C "$repo_root" rev-parse --path-format=absolute --git-common-dir)
  git_dir=$(git -C "$repo_root" rev-parse --path-format=absolute --git-dir)
  if [[ "$git_common_dir" != "$repo_root" && "$git_common_dir" != "$repo_root/"* ]]; then
    git_mounts+=(-v "$git_common_dir:$git_common_dir:ro")
  fi
  if [[ "$git_dir" != "$repo_root" && "$git_dir" != "$repo_root/"* \
     && "$git_dir" != "$git_common_dir" && "$git_dir" != "$git_common_dir/"* ]]; then
    git_mounts+=(-v "$git_dir:$git_dir:ro")
  fi
fi

# Build the Alpine 3.24 builder image on demand, keyed by Dockerfile + rust-toolchain.toml.
rust_toolchain=$(sed -n 's/^channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$repo_root/rust-toolchain.toml")
if [[ -z "$rust_toolchain" ]]; then
  echo "error: failed to parse channel from rust-toolchain.toml" >&2
  exit 1
fi
source "$repo_root/.github/ci/pins.env"
case "$docker_arch" in
  amd64) sccache_sha256=$SCCACHE_X86_64_SHA256 ;;
  arm64) sccache_sha256=$SCCACHE_AARCH64_SHA256 ;;
esac
img_hash=$(sha256sum "$repo_root/ci/musl-builder.Dockerfile" "$repo_root/rust-toolchain.toml" "$repo_root/.github/ci/pins.env" | sha256sum | cut -c1-12)
image="${HONK_MUSL_BUILDER_IMAGE:-honk-musl-builder:${docker_arch}-${rust_toolchain}-${img_hash}}"

if ! "$engine" image inspect "$image" >/dev/null 2>&1; then
  echo "Building $image (Alpine 3.24, Rust $rust_toolchain, linux/$docker_arch)..." >&2
  "$engine" build \
    --platform "linux/$docker_arch" \
    --build-arg "RUST_TOOLCHAIN=$rust_toolchain" \
    --build-arg "SCCACHE_VERSION=$SCCACHE_VERSION" \
    --build-arg "SCCACHE_SHA256=$sccache_sha256" \
    -f "$repo_root/ci/musl-builder.Dockerfile" \
    -t "$image" \
    "$repo_root/ci"
fi

# Mount only Cargo's registry/git caches so host ~/.cargo/config.toml never leaks into Alpine.
host_cargo_home="${CARGO_HOME:-$HOME/.cargo}"
mkdir -p "$host_cargo_home/registry" "$host_cargo_home/git"

uid=$(id -u)
gid=$(id -g)
user_args=(-u "$uid:$gid")
if (( uid != 0 )) && grep -qx true <<<"$("$engine" info --format '{{.Host.Security.Rootless}}' 2>/dev/null)"; then
  user_args=(--userns=keep-id -u "$uid:$gid")
fi

extra_env=()
if [[ -n "${GITHUB_REF:-}" ]]; then
  extra_env+=(-e "GITHUB_REF=$GITHUB_REF")
fi
if [[ -n "${CARGO_BUILD_JOBS:-}" ]]; then
  extra_env+=(-e "CARGO_BUILD_JOBS=$CARGO_BUILD_JOBS")
fi
if [[ "${HONK_SCCACHE:-}" == "1" ]]; then
  # GHA cache backend credentials are short-lived per-job values; pass
  # them only for opt-in sccache builds. Cache failure must not break
  # the shipped build, hence IGNORE_SERVER_IO_ERROR.
  extra_env+=(
    -e "RUSTC_WRAPPER=/usr/local/bin/sccache-musl-wrapper"
    -e "SCCACHE_GHA_ENABLED=on"
    -e "SCCACHE_GHA_VERSION=honk-linux-${docker_arch}-${cargo_profile}-v1"
    -e "SCCACHE_GHA_RW_MODE=${SCCACHE_GHA_RW_MODE:-READ_ONLY}"
    -e "SCCACHE_IGNORE_SERVER_IO_ERROR=1"
    -e "CARGO_INCREMENTAL=0"
    -e "HONK_SCCACHE=1"
  )
  for v in ACTIONS_RESULTS_URL ACTIONS_CACHE_URL ACTIONS_RUNTIME_TOKEN ACTIONS_CACHE_SERVICE_V2; do
    if [[ -n "${!v:-}" ]]; then
      extra_env+=(-e "$v=${!v}")
    fi
  done
fi

# Use target-scoped RUSTFLAGS so host proc-macro dylibs stay unaffected while the
# musl target binary links statically against Alpine 3.24 libc.a, libstdc++.a, and libunwind.a.
"$engine" run --rm \
  --platform "linux/$docker_arch" \
  "${user_args[@]}" \
  -v "$repo_root:/src" \
  -w /src \
  -v "$host_cargo_home/registry:/cargo/registry" \
  -v "$host_cargo_home/git:/cargo/git" \
  "${git_mounts[@]}" \
  "${extra_env[@]}" \
  -e "HOME=/tmp" \
  -e "CARGO_TERM_COLOR=${CARGO_TERM_COLOR:-auto}" \
  -e "CARGO_TARGET_${target_env_key}_RUSTFLAGS=-C target-feature=+crt-static -C link-self-contained=no" \
  -e "GIT_CONFIG_COUNT=1" \
  -e "GIT_CONFIG_KEY_0=safe.directory" \
  -e "GIT_CONFIG_VALUE_0=*" \
  -e "HONK_HOST_REV=$host_rev" \
  -e "HONK_PKG=$pkg" \
  -e "HONK_BIN=$bin_name" \
  -e "HONK_TARGET=$target" \
  -e "HONK_CARGO_PROFILE=$cargo_profile" \
  "$image" \
  sh -eu -c '
    if [ -n "$HONK_HOST_REV" ]; then
      ctr_rev=$(git rev-parse --short=12 HEAD)
      if [ "$ctr_rev" != "$HONK_HOST_REV" ]; then
        echo "error: container git revision ($ctr_rev) != host ($HONK_HOST_REV)" >&2
        exit 1
      fi
    fi
    cargo build --locked --profile "$HONK_CARGO_PROFILE" -p "$HONK_PKG" --target "$HONK_TARGET" "$@"
    if [ "${HONK_SCCACHE:-}" = "1" ]; then
      echo "=== sccache stats ==="
      sccache --show-stats || true
    fi
    bin="target/$HONK_TARGET/$HONK_CARGO_PROFILE/$HONK_BIN"
    if readelf -l "$bin" | grep -q INTERP; then
      echo "error: $bin is dynamically linked (PT_INTERP present)" >&2
      readelf -l "$bin" | grep INTERP >&2
      exit 1
    fi
    if readelf -d "$bin" 2>/dev/null | grep -q NEEDED; then
      echo "error: $bin has shared library dependencies (DT_NEEDED present)" >&2
      readelf -d "$bin" | grep NEEDED >&2
      exit 1
    fi
  ' -- "$@"

bin="$repo_root/target/$target/$cargo_profile/$bin_name"
actual_version=$("$bin" --version)
if [[ "$pkg" != "honk-box" && -n "$expected_version" && "$actual_version" != "$bin_name $expected_version" ]]; then
  echo "error: unexpected --version output: got '$actual_version', expected '$bin_name $expected_version'" >&2
  exit 1
fi
echo "Verified static musl binary: $bin ($actual_version)"
