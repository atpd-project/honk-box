#!/usr/bin/env python3
"""Feature-matrix and dependency-disappearance gate for honk-box PR 4d+.

Verifies:
1. Zero `with_*` features anywhere in workspace `cargo metadata`.
2. Zero `gateway` feature in `honk-native-api`.
3. `honk-box` default set is empty (`default = []`, opt-in aligned with sing-box).
4. Default (empty), full, every single-on, every single-off (full minus one),
   and key pairwise feature combinations pass `cargo check --all-targets`.
5. P0 `cargo tree -e features` disappearance assertions (and eBPF/Native separation).
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time

EXPECTED_DEFAULT: list[str] = []

EXPECTED_USER_FEATURES: list[str] = [
    "acme",
    "clash_api",
    "cloudflared",
    "ebpf",
    "grpc",
    "jemalloc",
    "mcp",
    "naive_outbound",
    "quic",
    "reality",
    "tailscale",
    "tsubasa",
    "v2ray_api",
    "wireguard",
]

EXCLUDED_FROM_MATRIX = {"default"}

KEY_PAIRS = [
    ("ebpf", "mcp"),
    ("clash_api", "v2ray_api"),
    ("ebpf", "clash_api"),
    ("ebpf", "v2ray_api"),
    ("tailscale", "wireguard"),
    ("quic", "naive_outbound"),
    ("acme", "reality"),
    ("grpc", "reality"),
]

EMPTY_FORBIDDEN_DEPS = [
    "aya-log",
    "honk-ebpf-runtime",
    "honk-tailscale",
    "honk-proto-tailscale",
    "honk-proto-wireguard",
    "honk-proto-masque",
    "honk-proto-naive",
    "honk-proto-hysteria2",
    "honk-proto-tuic",
    "honk-proto-tsubasa",
    "honk-tsubasa",
    "honk-clash-api",
    "honk-mcp",
    "tikv-jemallocator",
    "instant-acme",
    "prost",
]
# Note: `aya` (and its transitive `aya-obj`) is pulled unconditionally by protected
# `honk-ebpf-common` on Linux/Android; `honk-native-api` is always-on;
# `honk-proto-trusttunnel` is pulled unconditionally by `honk-outbound` (lightweight protocol).


def run(cmd: list[str]) -> subprocess.CompletedProcess[str]:
    print(f"+ {' '.join(cmd)}", flush=True)
    return subprocess.run(cmd, text=True, capture_output=True)


def check_metadata() -> list[str]:
    proc = run(["cargo", "metadata", "--no-deps", "--format-version", "1"])
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        sys.exit(proc.returncode)
    meta = json.loads(proc.stdout)
    errors: list[str] = []
    honk_box_features: list[str] = []

    for pkg in meta["packages"]:
        name = pkg["name"]
        features = pkg.get("features", {})
        for feat in features:
            if feat.startswith("with_"):
                errors.append(f"forbidden with_* feature: {name}/{feat}")
        if name == "honk-native-api" and "gateway" in features:
            errors.append("forbidden alias feature: honk-native-api/gateway")
        if name == "honk-box":
            if "core" in features:
                errors.append("forbidden compat feature: honk-box/core (removed in 4e)")
            actual_default = sorted(features.get("default", []))
            if actual_default != EXPECTED_DEFAULT:
                errors.append(
                    f"honk-box default mismatch: actual={actual_default} expected={EXPECTED_DEFAULT}"
                )
            honk_box_features = sorted(
                feat for feat in features if feat not in EXCLUDED_FROM_MATRIX
            )

    if honk_box_features != EXPECTED_USER_FEATURES:
        errors.append(
            f"honk-box user-facing features mismatch: actual={honk_box_features} expected={EXPECTED_USER_FEATURES}"
        )
    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        sys.exit(1)

    print(f"Metadata OK: 0 with_* features, 0 native-api/gateway, default={EXPECTED_DEFAULT}")
    print(f"Discovered {len(honk_box_features)} user-facing features: {honk_box_features}")
    return honk_box_features


def tree_lines(
    features: str,
    edge_kinds: str = "normal",
    *,
    no_default_features: bool = True,
) -> list[str]:
    cmd = [
        "cargo",
        "tree",
        "--locked",
        "-p",
        "honk-box",
        "-e",
        edge_kinds,
    ]
    if no_default_features:
        cmd.append("--no-default-features")
    cmd += ["--prefix", "none"]
    if features:
        cmd += ["--features", features]
    proc = run(cmd)
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        sys.exit(proc.returncode)
    return [line.strip() for line in proc.stdout.splitlines() if line.strip()]


def tree_packages(features: str, *, no_default_features: bool = True) -> set[str]:
    return {
        line.split(" ", 1)[0]
        for line in tree_lines(features, "normal", no_default_features=no_default_features)
    }


def check_dependency_trees() -> None:
    empty_pkgs = tree_packages("")
    leaked = sorted(dep for dep in EMPTY_FORBIDDEN_DEPS if dep in empty_pkgs)
    if leaked:
        print(f"ERROR: --no-default-features leaked forbidden deps: {leaked}", file=sys.stderr)
        sys.exit(1)
    if "honk-native-api" not in empty_pkgs:
        print("ERROR: --no-default-features missing always-on honk-native-api", file=sys.stderr)
        sys.exit(1)
    print(
        f"Tree OK (empty): has honk-native-api, none of {len(EMPTY_FORBIDDEN_DEPS)} forbidden deps present"
    )

    default_pkgs = tree_packages("", no_default_features=False)
    default_leaked = sorted(dep for dep in EMPTY_FORBIDDEN_DEPS if dep in default_pkgs)
    if default_leaked:
        print(f"ERROR: bare default cargo tree leaked forbidden deps: {default_leaked}", file=sys.stderr)
        sys.exit(1)
    if "honk-native-api" not in default_pkgs:
        print("ERROR: bare default cargo tree missing always-on honk-native-api", file=sys.stderr)
        sys.exit(1)
    print(
        f"Tree OK (bare default): has honk-native-api, none of {len(EMPTY_FORBIDDEN_DEPS)} forbidden deps present"
    )

    ebpf_pkgs = tree_packages("ebpf")
    for dep in ("honk-native-api", "honk-ebpf-runtime"):
        if dep not in ebpf_pkgs:
            print(f"ERROR: --features ebpf missing {dep}", file=sys.stderr)
            sys.exit(1)
    ebpf_inv = run(
        [
            "cargo",
            "tree",
            "--locked",
            "-p",
            "honk-box",
            "-e",
            "features",
            "-i",
            "honk-ebpf-runtime",
            "--no-default-features",
            "--prefix",
            "none",
            "--features",
            "ebpf",
        ]
    )
    if ebpf_inv.returncode != 0:
        sys.stderr.write(ebpf_inv.stderr)
        sys.exit(ebpf_inv.returncode)
    if 'honk-ebpf-runtime feature "native_api"' not in {
        line.strip() for line in ebpf_inv.stdout.splitlines() if line.strip()
    }:
        print(
            'ERROR: --features ebpf did not enable honk-ebpf-runtime feature "native_api"',
            file=sys.stderr,
        )
        sys.exit(1)
    print("Tree OK (ebpf): has honk-native-api, honk-ebpf-runtime, and honk-ebpf-runtime/native_api")

    clash_only = tree_packages("clash_api")
    if "honk-clash-api" not in clash_only:
        print("ERROR: --features clash_api missing honk-clash-api", file=sys.stderr)
        sys.exit(1)
    if "prost" in clash_only:
        print("ERROR: --features clash_api unexpectedly pulled prost", file=sys.stderr)
        sys.exit(1)
    print("Tree OK (clash_api only): has honk-clash-api, no prost")

    v2ray_lines = set(tree_lines("v2ray_api", "features"))
    v2ray_pkgs = {line.split(" ", 1)[0] for line in v2ray_lines}
    for dep in ("honk-clash-api", "prost"):
        if dep not in v2ray_pkgs:
            print(f"ERROR: --features v2ray_api missing {dep}", file=sys.stderr)
            sys.exit(1)
    if 'honk-clash-api feature "clash_api"' in v2ray_lines:
        print(
            'ERROR: --features v2ray_api unexpectedly enabled honk-clash-api feature "clash_api"',
            file=sys.stderr,
        )
        sys.exit(1)
    print('Tree OK (v2ray_api only): has honk-clash-api and prost, no clash_api feature')

    clash_v2ray = tree_packages("clash_api,v2ray_api")
    for dep in ("honk-clash-api", "prost"):
        if dep not in clash_v2ray:
            print(f"ERROR: --features clash_api,v2ray_api missing {dep}", file=sys.stderr)
            sys.exit(1)
    print("Tree OK (clash_api,v2ray_api): has both honk-clash-api and prost")


def build_combos(features: list[str]) -> list[tuple[str, list[str]]]:
    combos: list[tuple[str, list[str]]] = [("default", [])]
    for feat in features:
        combos.append((f"on:{feat}", ["--no-default-features", "--features", feat]))
    for a, b in KEY_PAIRS:
        if a in features and b in features:
            combos.append((f"pair:{a}+{b}", ["--no-default-features", "--features", f"{a},{b}"]))
    combos.append(("full", ["--no-default-features", "--features", ",".join(features)]))
    for feat in features:
        without = [f for f in features if f != feat]
        combos.append((f"off:{feat}", ["--no-default-features", "--features", ",".join(without)]))
    return combos


def slice_shard(
    combos: list[tuple[str, list[str]]],
    shard_idx: int,
    shard_total: int,
) -> list[tuple[str, list[str]]]:
    # Contiguous slices keep heavy `full`/`off:*` combos grouped on dedicated
    # shards so `default`/`on:*`/`pair:*` shards never compile all 13 features.
    n = len(combos)
    base, rem = divmod(n, shard_total)
    start = shard_idx * base + min(shard_idx, rem)
    end = start + base + (1 if shard_idx < rem else 0)
    return combos[start:end]


def run_check_matrix(
    features: list[str],
    shard_idx: int = 0,
    shard_total: int = 1,
) -> None:
    combos = build_combos(features)
    selected = slice_shard(combos, shard_idx, shard_total)
    print(
        f"Running shard {shard_idx}/{shard_total}: {len(selected)}/{len(combos)} combinations",
        flush=True,
    )
    failures: list[tuple[str, str]] = []
    for idx, (label, args) in enumerate(selected, 1):
        started = time.monotonic()
        proc = run(["cargo", "check", "--locked", "-p", "honk-box", "--all-targets", *args])
        elapsed = time.monotonic() - started
        status = "ok" if proc.returncode == 0 else "FAIL"
        print(f"[{idx}/{len(selected)}] {label}: {status} ({elapsed:.1f}s)", flush=True)
        if proc.returncode != 0:
            failures.append((label, proc.stderr[-2500:]))

    print(f"Executed {len(selected)} feature-matrix combinations:")
    for label, _ in selected:
        print(f"  - {label}")
    if failures:
        for label, tail in failures:
            print(f"\n=== FAIL: {label} ===\n{tail}", file=sys.stderr)
        sys.exit(1)
    print(
        f"Feature matrix OK (shard {shard_idx}/{shard_total}): {len(selected)}/{len(selected)} combinations compiled"
    )


def parse_args(argv: list[str]) -> tuple[int, int]:
    parser = argparse.ArgumentParser(description="Feature-matrix and dependency-disappearance gate")
    parser.add_argument("--shard", default="0/1", help="Shard spec <index>/<total>")
    ns = parser.parse_args(argv)
    if "/" not in ns.shard:
        parser.error("--shard must be <index>/<total>")
    raw_idx, raw_total = ns.shard.split("/", 1)
    try:
        idx, total = int(raw_idx), int(raw_total)
    except ValueError:
        parser.error("--shard must contain integers <index>/<total>")
    if not (total >= 1 and 0 <= idx < total):
        parser.error("--shard requires total >= 1 and 0 <= index < total")
    return (idx, total)


def main() -> int:
    shard_idx, shard_total = parse_args(sys.argv[1:])
    features = check_metadata()
    if shard_idx == 0:
        check_dependency_trees()
    run_check_matrix(features, shard_idx, shard_total)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
