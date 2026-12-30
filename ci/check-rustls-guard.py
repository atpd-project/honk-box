#!/usr/bin/env python3
"""CI guard: prevent production `rustls` regressions in `honk-box` (#394).

Checks normal (non-dev, non-build) Cargo dependency graphs for `honk-box` using
`cargo tree --locked -e normal`:

1. Full shipped Linux features (including `acme`, read from
   `.github/workflows/build.yml`):
   `rustls`, `rustls-webpki`, `rustls-platform-verifier`, and `hyper-rustls`
   MUST NOT appear at all (0 paths; post-#394 Lanes B+C strict zero-rustls).
2. Shipped Linux features without `acme`:
   `rustls`, `rustls-webpki`, `rustls-platform-verifier`, and `hyper-rustls`
   MUST NOT appear at all.
3. Minimal (`--no-default-features`):
   `rustls` MUST NOT appear at all.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BUILD_WORKFLOW = ROOT / ".github" / "workflows" / "build.yml"

DEFAULT_LINUX_FEATURES = (
    "ebpf,jemalloc,clash_api,tailscale,quic,naive_outbound,"
    "wireguard,cloudflared,grpc,reality,mcp,acme"
)

STRICT_FORBIDDEN_ROOT_PKGS = (
    "rustls",
    "rustls-webpki",
    "rustls-platform-verifier",
    "hyper-rustls",
)
HIGHLIGHTED_CULPRITS = frozenset({"quinn", "quinn-proto", "reqwest", "instant-acme"})

DEPTH_LINE_RE = re.compile(r"^(\d+)([A-Za-z0-9_-]+)\s+v\S+")
MISSING_PKG_MARKER = "did not match any packages"


def read_shipped_linux_features(build_yml: pathlib.Path = BUILD_WORKFLOW) -> list[str]:
    """Read `LINUX_FEATURES` from `.github/workflows/build.yml`."""
    if not build_yml.is_file():
        return DEFAULT_LINUX_FEATURES.split(",")
    text = build_yml.read_text(encoding="utf-8")
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("#"):
            continue
        m = re.match(r"^LINUX_FEATURES:\s*([a-z0-9_,]+)\s*$", stripped)
        if m:
            return m.group(1).split(",")
    raise RuntimeError(f"LINUX_FEATURES not found in {build_yml}")


def parse_inverted_tree(stdout: str) -> tuple[str | None, dict[str, set[str]]]:
    """Parse `cargo tree -i <pkg> --prefix depth` into (root_pkg, adj[dep] -> dependents)."""
    root: str | None = None
    adj: dict[str, set[str]] = {}
    stack: list[str] = []
    for raw in stdout.splitlines():
        line = raw.strip()
        if not line:
            continue
        m = DEPTH_LINE_RE.match(line)
        if not m:
            continue
        depth = int(m.group(1))
        pkg = m.group(2)
        if depth == 0:
            root = pkg
            adj.setdefault(pkg, set())
            stack = [pkg]
            continue
        if depth > len(stack):
            raise ValueError(
                f"malformed cargo tree depth {depth} (stack depth {len(stack)}): {raw!r}"
            )
        stack = stack[:depth]
        parent = stack[-1]
        adj.setdefault(parent, set()).add(pkg)
        adj.setdefault(pkg, set())
        stack.append(pkg)
    return root, adj


def find_disallowed_paths(
    stdout: str,
    *,
    max_paths: int = 20,
) -> list[str]:
    """Return human-readable violating reverse-dependency chains from `cargo tree -i`.

    Strict zero-rustls mode (#394 Lanes B+C): every reverse-dependency path from
    a forbidden target package is a violation (no allowlist remains).
    """
    root, adj = parse_inverted_tree(stdout)
    if root is None:
        return []

    violations: list[str] = []

    def dfs(node: str, path: list[str]) -> None:
        if len(violations) >= max_paths:
            return
        if node in HIGHLIGHTED_CULPRITS:
            violations.append(f"forbidden crate {node!r}: {' -> '.join(path)}")
            return
        dependents = sorted(adj.get(node, ()))
        if not dependents:
            violations.append(f"disallowed path: {' -> '.join(path)}")
            return
        for dep in dependents:
            if dep in path:
                violations.append(f"disallowed cycle: {' -> '.join([*path, dep])}")
                continue
            dfs(dep, [*path, dep])

    dfs(root, [root])
    return violations


def run_cargo_tree_invert(
    target_pkg: str,
    features: list[str],
    *,
    cwd: pathlib.Path = ROOT,
) -> tuple[bool, str]:
    """Run `cargo tree --locked -e normal -i <target_pkg> -p honk-box ...`.

    Returns `(present, stdout)`. Fails closed on any cargo error other than the
    target package being absent from the resolved normal dependency graph.
    """
    cmd = [
        "cargo",
        "tree",
        "--locked",
        "-e",
        "normal",
        "-i",
        target_pkg,
        "-p",
        "honk-box",
        "--no-default-features",
        "--prefix",
        "depth",
    ]
    if features:
        cmd += ["--features", ",".join(features)]
    proc = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True)
    if proc.returncode == 0:
        if not proc.stdout.strip():
            # `cargo tree` exits 0 with empty stdout ("warning: nothing to print.")
            # when the package exists in Cargo.lock (e.g. dev-dependencies or
            # inactive weak optional deps) but is absent from `-e normal`.
            return False, ""
        return True, proc.stdout
    if MISSING_PKG_MARKER in proc.stderr:
        return False, ""
    raise RuntimeError(
        f"command failed (exit {proc.returncode}): {' '.join(cmd)}\n{proc.stderr.strip()}"
    )


def check_workspace(cwd: pathlib.Path = ROOT) -> list[str]:
    """Run all strict zero-rustls production dependency-graph assertions."""
    linux_features = read_shipped_linux_features(cwd / ".github" / "workflows" / "build.yml")
    no_acme_features = [f for f in linux_features if f != "acme"]
    errors: list[str] = []

    # 1. Shipped Linux features (including `acme`): strict zero rustls stack.
    for pkg in STRICT_FORBIDDEN_ROOT_PKGS:
        present, stdout = run_cargo_tree_invert(pkg, linux_features, cwd=cwd)
        if present:
            bad = find_disallowed_paths(stdout)
            if not bad:
                bad = [f"{pkg} unexpectedly present in normal dependency graph"]
            errors.extend(f"[shipped-linux:{pkg}] {item}" for item in bad)
        else:
            print(f"[rustls-guard] shipped-linux: {pkg} absent (ok)")

    # 2. Shipped Linux features WITHOUT `acme`: strict zero rustls stack.
    for pkg in STRICT_FORBIDDEN_ROOT_PKGS:
        present, stdout = run_cargo_tree_invert(pkg, no_acme_features, cwd=cwd)
        if present:
            bad = find_disallowed_paths(stdout)
            if not bad:
                bad = [f"{pkg} unexpectedly present in normal dependency graph"]
            errors.extend(f"[shipped-linux-no-acme:{pkg}] {item}" for item in bad)
        else:
            print(f"[rustls-guard] shipped-linux-no-acme: {pkg} absent (ok)")

    # 3. Minimal (`--no-default-features`): rustls must be completely absent.
    present, stdout = run_cargo_tree_invert("rustls", [], cwd=cwd)
    if present:
        bad = find_disallowed_paths(stdout)
        if not bad:
            bad = ["rustls unexpectedly present in --no-default-features graph"]
        errors.extend(f"[minimal] {item}" for item in bad)
    else:
        print("[rustls-guard] minimal (--no-default-features): rustls absent (ok)")

    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Guard honk-box normal dependency graphs against rustls regressions (#394)."
    )
    parser.add_argument(
        "--cwd",
        type=pathlib.Path,
        default=ROOT,
        help="Repository root (defaults to parent of ci/)",
    )
    args = parser.parse_args(argv)
    try:
        errors = check_workspace(args.cwd)
    except RuntimeError as exc:
        print(f"rustls-guard ERROR: {exc}", file=sys.stderr)
        return 2
    if errors:
        print("rustls-guard FAILED (#394):", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1
    print("rustls-guard OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
