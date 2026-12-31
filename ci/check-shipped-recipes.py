#!/usr/bin/env python3
"""Guard: shipped release recipes stay one capability superset.

Every platform package is the same adaptive client+server binary; recipes
may differ only by platform-forbidden capabilities:

- ebpf: linux/android only (compile_error elsewhere)
- jemalloc: not shipped on windows/android

clash_api and v2ray_api are deliberately not shipped (#364 clash retirement);
mcp ships everywhere. Any role-named package, recipe drift, or profile drift fails
here instead of silently shipping a lesser binary.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BUILD = ROOT / ".github" / "workflows" / "build.yml"
RELEASE = ROOT / ".github" / "workflows" / "release.yml"

COPIES = (
    ".github/workflows/release.yml",
    ".github/workflows/bench.yml",
    ".github/workflows/stress-compare.yml",
    "ci/build-android.sh",
    "Justfile",
)

SUPERSET = [
    "ebpf", "jemalloc", "tailscale", "quic", "naive_outbound",
    "wireguard", "cloudflared", "grpc", "reality", "mcp", "acme",
]
EXPECTED = {
    "LINUX_FEATURES": SUPERSET,
    "HONK_ANDROID_FEATURES": [f for f in SUPERSET if f != "jemalloc"],
    "FEATURES": [f for f in SUPERSET if f not in ("ebpf", "jemalloc")],
}

ASSET_RE = re.compile(
    r"honk(?:-(?:[a-zA-Z0-9_]+|\$\{\{[^}]+\}\}|\$\{[^}]+\}))+"
    r"\.(?:tar\.gz|zip|deb|exe|rpm|apk)"
)
PKG_VAR_RE = re.compile(
    r'(?:pkg|pkgName)\s*=\s*"?(honk(?:-(?:[a-zA-Z0-9_]+|\$\{\{[^}]+\}\}|\$\{[^}]+\}))+)"?'
)
ARTIFACT_NAME_RE = re.compile(
    r"^\s*name:\s*(honk(?:-(?:[a-zA-Z0-9_]+|\$\{\{[^}]+\}\}|\$\{[^}]+\}))+)\s*$",
    re.M,
)


def strip_comments(raw: str) -> str:
    return "\n".join(
        line for line in raw.splitlines()
        if not line.lstrip().startswith("#")
    )


def extract_asset_names(text: str) -> list[str]:
    names = set(ASSET_RE.findall(text))
    names.update(PKG_VAR_RE.findall(text))
    names.update(ARTIFACT_NAME_RE.findall(text))
    return sorted(names)


def check_recipes(build_raw: str, release_raw: str) -> list[str]:
    # Ignore comment lines: they document retired packages / unshipped features.
    build_text = strip_comments(build_raw)
    release_text = strip_comments(release_raw)
    errors = []
    for name, expected in EXPECTED.items():
        m = re.search(rf"^\s*{name}:\s*([a-z0-9_,]+)\s*$", build_text, re.M)
        if not m:
            errors.append(f"{name}: recipe not found in build.yml")
            continue
        got = m.group(1).split(",")
        if "clash_api" in got:
            errors.append(f"{name}: clash_api must not ship (#364); remove it from the recipe")
        if got != expected:
            errors.append(f"{name}: {','.join(got)} != expected {','.join(expected)}")
    if "v2ray_api" in build_text:
        errors.append("v2ray_api must not ship (#364); remove it from recipes")
    # Shipped Linux and Windows packages use the compact `release` profile (#394);
    # Android ships `release-android` to preserve pre-#394 compact control-plane sizing.
    if build_text.count("HONK_CARGO_PROFILE=release") != 1:
        errors.append("expected exactly 1 HONK_CARGO_PROFILE=release in build.yml")
    if "release-perf" in build_text:
        errors.append("build.yml must ship the `release` profile, not `release-perf` (#394)")
    if 'target/${{ matrix.target }}/release/honk-box' not in build_text:
        errors.append("Linux package must install the release binary")
    if not re.search(r"^\s*HONK_ANDROID_PROFILE:\s*release-android\s*$", build_text, re.M):
        errors.append("build.yml must set HONK_ANDROID_PROFILE: release-android (#394)")
    if 'target/${ANDROID_TARGET}/${HONK_ANDROID_PROFILE}/honk-box' not in build_text:
        errors.append("Android package must install the release-android binary")
    for label, text in (("build.yml", build_text), ("release.yml", release_text)):
        for forbidden in ("build-linux-server", "LINUX_SERVER_FEATURES"):
            if forbidden in text:
                errors.append(f"{label}: forbidden legacy reference {forbidden!r} must not return")
        for banned in ("honk-box-server-windows", "honk-server.exe", "honk-box-client"):
            if banned in text:
                errors.append(f"{label}: role-named package {banned!r} must not return")
        assets = extract_asset_names(text)
        if not assets:
            errors.append(f"{label}: no release asset names extracted")
        for asset in assets:
            lower = asset.lower()
            if "server" in lower or "client" in lower:
                errors.append(f"{label}: role-named release asset {asset!r} must not contain 'server' or 'client'")
    return errors


def main() -> int:
    errors = check_recipes(BUILD.read_text(encoding="utf-8"), RELEASE.read_text(encoding="utf-8"))
    # Builds that copy a shipped recipe or feed a release gate or deployment.
    for path in COPIES:
        if "clash_api" in strip_comments((ROOT / path).read_text(encoding="utf-8")):
            errors.append(f"{path}: clash_api must not ship (#364); remove it from the recipe")
    if errors:
        print("shipped-recipe guard FAILED:")
        for e in errors:
            print(f"  - {e}")
        return 1
    print("shipped recipes unified: superset minus platform-forbidden only")
    return 0


if __name__ == "__main__":
    sys.exit(main())
