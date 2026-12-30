#!/usr/bin/env python3
"""CI guard: prevent production `rustls` regressions in `honk-box` (#394).

Checks normal (non-dev, non-build) Cargo dependency graphs for `honk-box` using
`cargo tree --locked -e normal`:

1. Minimal (`--no-default-features`) and shipped Linux features without `acme`:
   `rustls`, `rustls-webpki`, and `rustls-platform-verifier` MUST NOT appear at
   all.
2. Full shipped Linux features (including `acme`, read from
   `.github/workflows/build.yml`):
   - `rustls` may be completely absent (post-#394 Lane C target), OR
   - `rustls` may enter ONLY through the single temporary allowlisted
     `instant-acme` path (`#394`: pending ACME migration off `hyper-rustls`).
   - Any path through `quinn`, `quinn-proto`, `reqwest`, direct `hyper-rustls`
     outside `instant-acme`, or any other crate FAILS this guard.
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

# Temporary single allowlist (#394): until Lane C removes `instant-acme`'s
# `hyper-rustls`/`rustls` transport, `rustls` is permitted in the `acme`-enabled
# graph ONLY if every reverse-dependency path from `rustls` passes through
# `instant-acme` via these intermediate glue crates alone.
ALLOWLIST_ACME_SINK = "instant-acme"
ALLOWLIST_ACME_INTERMEDIATES = frozenset(
    {
        "rustls",
        "hyper-rustls",
        "tokio-rustls",
        "rustls-platform-verifier",
    }
)
FORBIDDEN_CRATES = frozenset({"quinn", "quinn-proto", "reqwest"})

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
    allow_instant_acme: bool,
    max_paths: int = 20,
) -> list[str]:
    """Return human-readable violating reverse-dependency chains from `cargo tree -i`."""
    root, adj = parse_inverted_tree(stdout)
    if root is None:
        return []

    violations: list[str] = []

    def dfs(node: str, path: list[str]) -> None:
        if len(violations) >= max_paths:
            return
        if node in FORBIDDEN_CRATES:
            violations.append(f"forbidden crate {node!r}: {' -> '.join(path)}")
            return
        if allow_instant_acme and node == ALLOWLIST_ACME_SINK:
            # Every crate strictly between root and `instant-acme` must be in the
            # narrow allowlisted intermediate set (e.g. hyper-rustls/tokio-rustls).
            bad_mid = [p for p in path[:-1] if p not in ALLOWLIST_ACME_INTERMEDIATES]
            if bad_mid:
                violations.append(
                    f"unexpected intermediate(s) {bad_mid!r} before {ALLOWLIST_ACME_SINK}: "
                    f"{' -> '.join(path)}"
                )
            return
        if not allow_instant_acme:
            # Strict zero-rustls mode: any immediate dependent (or root alone) fails.
            dependents = sorted(adj.get(node, ()))
            if not dependents:
                violations.append(f"disallowed path: {' -> '.join(path)}")
                return
            for dep in dependents:
                if dep in path:
                    violations.append(f"disallowed cycle: {' -> '.join([*path, dep])}")
                    continue
                dfs(dep, [*path, dep])
            return

        # `allow_instant_acme=True` and `node` is not yet `instant-acme`:
        if node not in ALLOWLIST_ACME_INTERMEDIATES:
            violations.append(
                f"non-ACME path (not allowlisted under #394): {' -> '.join(path)}"
            )
            return
        dependents = sorted(adj.get(node, ()))
        if not dependents:
            violations.append(
                f"path terminated without reaching {ALLOWLIST_ACME_SINK!r}: {' -> '.join(path)}"
            )
            return
        for dep in dependents:
            if dep in path:
                violations.append(f"cycle before {ALLOWLIST_ACME_SINK!r}: {' -> '.join([*path, dep])}")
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
    target package being absent from the resolved dependency graph.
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
        return True, proc.stdout
    if MISSING_PKG_MARKER in proc.stderr:
        return False, ""
    raise RuntimeError(
        f"command failed (exit {proc.returncode}): {' '.join(cmd)}\n{proc.stderr.strip()}"
    )


def check_workspace(cwd: pathlib.Path = ROOT) -> list[str]:
    """Run all production rustls dependency-graph assertions."""
    linux_features = read_shipped_linux_features(cwd / ".github" / "workflows" / "build.yml")
    no_acme_features = [f for f in linux_features if f != "acme"]
    errors: list[str] = []

    # 1. Shipped Linux features (with `acme`): only the temporary `#394` instant-acme path.
    present, stdout = run_cargo_tree_invert("rustls", linux_features, cwd=cwd)
    if present:
        bad = find_disallowed_paths(stdout, allow_instant_acme=True)
        if bad:
            errors.extend(f"[shipped-linux] {item}" for item in bad)
        else:
            print(
                "[rustls-guard] shipped-linux: rustls present ONLY via temporary #394 "
                "allowlisted instant-acme path (0 quinn/quinn-proto/reqwest paths)"
            )
    else:
        print("[rustls-guard] shipped-linux: rustls absent (0 paths)")

    # 2. Shipped Linux features WITHOUT `acme`: rustls stack must be completely absent.
    for pkg in ("rustls", "rustls-webpki", "rustls-platform-verifier"):
        present, stdout = run_cargo_tree_invert(pkg, no_acme_features, cwd=cwd)
        if present:
            bad = find_disallowed_paths(stdout, allow_instant_acme=False)
            if not bad:
                bad = [f"{pkg} unexpectedly present in normal dependency graph"]
            errors.extend(f"[shipped-linux-no-acme:{pkg}] {item}" for item in bad)
        else:
            print(f"[rustls-guard] shipped-linux-no-acme: {pkg} absent (ok)")

    # 3. Minimal (`--no-default-features`): rustls must be completely absent.
    present, stdout = run_cargo_tree_invert("rustls", [], cwd=cwd)
    if present:
        bad = find_disallowed_paths(stdout, allow_instant_acme=False)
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
