#!/usr/bin/env python3
"""Guard: shipped release recipes stay one capability superset.

Every platform package is the same adaptive client+server binary; recipes
may differ only by platform-forbidden capabilities:

- ebpf: linux/android only (compile_error elsewhere)
- jemalloc: not shipped on windows/android

v2ray_api is deliberately not shipped (#364 clash retirement); mcp ships
everywhere. The Linux server package is the sole remaining role-named
package: it cannot be deleted until the compile-time entry fork is
replaced by runtime dispatch (#358), because the ebpf build lacks the
portable CLI surface (--store db, --tun/--auto-route). Any new
role-named package, recipe drift, or profile drift fails here instead
of silently shipping a lesser binary.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BUILD = ROOT / ".github" / "workflows" / "build.yml"

SUPERSET = [
    "ebpf", "jemalloc", "clash_api", "tailscale", "quic", "naive_outbound",
    "wireguard", "cloudflared", "grpc", "reality", "mcp", "acme",
]
EXPECTED = {
    "LINUX_FEATURES": SUPERSET,
    "LINUX_SERVER_FEATURES": [f for f in SUPERSET if f != "ebpf"],
    "HONK_ANDROID_FEATURES": [f for f in SUPERSET if f != "jemalloc"],
    "FEATURES": [f for f in SUPERSET if f not in ("ebpf", "jemalloc")],
}


def main() -> int:
    # Ignore comment lines: they document retired packages / unshipped features.
    text = "\n".join(
        line for line in BUILD.read_text().splitlines()
        if not line.lstrip().startswith("#")
    )
    errors = []
    for name, expected in EXPECTED.items():
        m = re.search(rf"^\s*{name}:\s*([a-z0-9_,]+)\s*$", text, re.M)
        if not m:
            errors.append(f"{name}: recipe not found in build.yml")
            continue
        got = m.group(1).split(",")
        if got != expected:
            errors.append(f"{name}: {','.join(got)} != expected {','.join(expected)}")
    if "v2ray_api" in text:
        errors.append("v2ray_api must not ship (#364); remove it from recipes")
    # Both Linux musl builds use release-perf, like Windows.
    if text.count("HONK_CARGO_PROFILE=release-perf") != 2:
        errors.append("both Linux musl builds must set HONK_CARGO_PROFILE=release-perf")
    if 'target/${{ matrix.target }}/release/honk-box' in text:
        errors.append("Linux package must install the release-perf binary")
    # No role-named packages beyond the documented Linux server exception.
    for banned in ("honk-box-server-windows", "honk-server.exe", "honk-box-client"):
        if banned in text:
            errors.append(f"role-named package {banned!r} must not return")
    if errors:
        print("shipped-recipe guard FAILED:")
        for e in errors:
            print(f"  - {e}")
        return 1
    print("shipped recipes unified: superset minus platform-forbidden only")
    return 0


if __name__ == "__main__":
    sys.exit(main())
