#!/usr/bin/env python3
"""Delete Actions caches nobody can use; over the cap, take from families over budget first.

A cache is readable from its own ref and, when it was saved on the default branch, from every
ref. So the newest copy on `testing` is worth keeping, and a copy on a pull request helps only
that pull request.
"""

import datetime as dt
import json
import os
import re
import subprocess

MIB = 1024 ** 2
DEFAULT_REF = "refs/heads/testing"
KEPT_REFS = {DEFAULT_REF, "refs/heads/main", "refs/heads/stable"}
PR_IDLE = dt.timedelta(days=3)
BRANCH_IDLE = dt.timedelta(days=1)

# MiB per family, first match wins. A `testing` copy of a listed family is never deleted for its size,
# so the sum has to fit in the cap. Sizes of 2027-01-01 plus headroom.
BUDGETS = (
    ("v0-rust-features-check-", 1300),
    ("v0-rust-test-", 750),
    ("v0-rust-ebpf-", 650),
    ("v0-rust-lint-", 600),
    ("v0-rust-windows-lint-", 650),
    ("v0-rust-windows-clippy-", 350),
    ("v0-rust-android-lint-", 500),
    ("v0-rust-ci-ebpf-", 150),
    ("v0-rust-linux-tsubasa-interop-", 500),
    ("android-ndk-", 750),
    ("kernel-floor-", 200),
    ("kernel-recent-", 200),
    ("chain-interop-", 100),
    ("bpf-linker-", 50),
    ("script-linters-", 10),
    ("virtme-", 5),
    ("ci-ebpf-obj-", 5),
    ("ci-ebpf-rt-obj-", 5),
    ("geo-", 50),
)
# Everything else together: builds and benchmarks that run by hand.
OTHER_BUDGET = 300


def family(key):
    """The budget entry a key belongs to, or None."""
    return next((prefix for prefix, _ in BUDGETS if key.startswith(prefix)), None)


def generation(cache):
    """Caches that replace one another: same ref and lane, other toolchain or lockfile."""
    key = cache["key"]
    if key.startswith(("v0-rust-", "musl-")):
        name = re.sub(r"(-[0-9a-f]{8,}){1,2}$", "", key)
        name = re.sub(r"-(\d+\.\d+\.\d+|nightly-\d{4}-\d\d-\d\d)(?=-)", "", name)
    elif key.startswith("ci-ebpf-"):
        name = key  # Tiny, and a running job that saw this key fails without it.
    else:
        name = family(key) or key
    return cache["ref"], name, cache.get("version")


def used(cache):
    return dt.datetime.fromisoformat(cache["last_accessed_at"].replace("Z", "+00:00"))


def plan(caches, live_refs, now, cap):
    """Return ([(cache, reason)], [warning])."""
    gone = {}
    newest = {}
    for c in sorted(caches, key=lambda c: c["created_at"], reverse=True):
        if newest.setdefault(generation(c), c) is not c:
            gone[c["id"]] = (c, "older generation")
    shared = {(c["key"], c.get("version")) for c in caches if c["ref"] == DEFAULT_REF}

    for c in caches:
        ref = c["ref"]
        if c["id"] in gone or ref in KEPT_REFS:
            continue
        idle = now - used(c)
        if ref not in live_refs:
            gone[c["id"]] = (c, "closed PR or deleted branch")
        elif (c["key"], c.get("version")) in shared:
            gone[c["id"]] = (c, "also on testing")
        elif idle > (PR_IDLE if ref.startswith("refs/pull/") else BRANCH_IDLE):
            gone[c["id"]] = (c, "idle")

    def size(items):
        return sum(c["size_in_bytes"] for c in items)

    def left():
        return [c for c in caches if c["id"] not in gone]

    warnings = []
    excess = size(left()) - cap
    for name, budget in (*BUDGETS, (None, OTHER_BUDGET), ("", 0)):
        # The last round is every family, for what the budgets did not free.
        items = left() if name == "" else [c for c in left() if family(c["key"]) == name]
        over = size(items) - budget * MIB
        for c in sorted(items, key=used):
            if excess <= 0 or over <= 0:
                break
            if c["ref"] == DEFAULT_REF and family(c["key"]):
                continue
            gone[c["id"]] = (c, "over total cap" if name == "" else "over family budget")
            excess -= c["size_in_bytes"]
            over -= c["size_in_bytes"]
        kept = size([c for c in items if c["ref"] == DEFAULT_REF])
        if name and kept > budget * MIB:
            warnings.append(f"{name}* holds {kept // MIB} MiB on testing, over its budget of {budget} MiB")
    if excess > 0:
        warnings.append(f"{excess // MIB} MiB over the cap of {cap // MIB} MiB is all needed on testing")
    return list(gone.values()), warnings


def api(path, items):
    """Every page of a listing; `items` is the jq path of its entries."""
    out = subprocess.check_output(["gh", "api", "--paginate", "--jq", items, path], text=True)
    return [json.loads(line) for line in out.splitlines()]


def main():
    repo = os.environ["REPO"]
    dry_run = os.environ.get("DRY_RUN") == "true"
    cap = int(float(os.environ.get("MAX_TOTAL_GB") or 7) * 1024 * MIB)
    caches = api(f"repos/{repo}/actions/caches?per_page=100", ".actions_caches[]")
    live = {"refs/heads/" + name for name in api(f"repos/{repo}/branches?per_page=100", ".[].name | tojson")}
    live |= {f"refs/pull/{n}/merge" for n in api(f"repos/{repo}/pulls?state=open&per_page=100", ".[].number")}
    gone, warnings = plan(caches, live, dt.datetime.now(dt.timezone.utc), cap)

    lines = [f"### Actions cache GC ({'dry run' if dry_run else 'live'})", "",
             "| Reason | MiB | Ref | Key |", "| --- | ---: | --- | --- |"]
    for c, reason in gone:
        lines.append(f"| {reason} | {c['size_in_bytes'] / MIB:.1f} | `{c['ref']}` | `{c['key']}` |")
    before = sum(c["size_in_bytes"] for c in caches)
    freed = sum(c["size_in_bytes"] for c, _ in gone)
    lines += ["", f"{len(caches)} caches, {before / 1024 / MIB:.2f} GiB; "
              f"{'would delete' if dry_run else 'deleting'} {len(gone)}, "
              f"leaving {(before - freed) / 1024 / MIB:.2f} GiB (cap {cap / 1024 / MIB:.2f})."]
    print("\n".join(lines))
    for w in warnings:
        print(f"::warning::{w}")
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as out:
            out.write("\n".join([*lines, *warnings]) + "\n")
    if dry_run:
        return
    for c, _ in gone:
        done = subprocess.run(["gh", "api", "-X", "DELETE", f"repos/{repo}/actions/caches/{c['id']}"],
                              capture_output=True, text=True)
        # Gone already: GitHub evicts on its own too.
        if done.returncode and "HTTP 404" not in done.stderr:
            raise SystemExit(done.stderr)


if __name__ == "__main__":
    main()
