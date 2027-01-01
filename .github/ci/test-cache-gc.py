#!/usr/bin/env python3
"""Check which caches cache-gc.py keeps."""

import datetime as dt
import importlib.util
import itertools
import pathlib

spec = importlib.util.spec_from_file_location("cache_gc", pathlib.Path(__file__).with_name("cache-gc.py"))
gc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gc)

NOW = dt.datetime(2027, 1, 2, tzinfo=dt.timezone.utc)
CAP = 7168 * gc.MIB
TESTING, PR, BRANCH = "refs/heads/testing", "refs/pull/480/merge", "refs/heads/tmp/x"
LIVE = {TESTING, PR, "refs/pull/479/merge", BRANCH}
WIN = "v0-rust-windows-lint-1.100.0-windows-Windows_NT-x64-e8515db5-"
ids = itertools.count(1)


def cache(key, ref, mib=10, hours=1, created=None):
    def at(h):
        return (NOW - dt.timedelta(hours=h)).isoformat().replace("+00:00", "Z")
    return {"id": next(ids), "key": key, "ref": ref, "version": "v", "size_in_bytes": mib * gc.MIB,
            "last_accessed_at": at(hours), "created_at": at(hours if created is None else created)}


def check(caches, reasons, cap=CAP, warn=0):
    gone, warnings = gc.plan(caches, LIVE, NOW, cap)
    got = {c["id"]: reason for c, reason in gone}
    assert [got.get(c["id"]) for c in caches] == reasons, [got.get(c["id"]) for c in caches]
    assert len(warnings) == warn, warnings


# A newer copy on a pull request does not replace the one every pull request can read.
check([cache(WIN + "aaaaaaaa", TESTING, hours=20), cache(WIN + "bbbbbbbb", PR)], [None, None])
check([cache("android-ndk-Linux-29", TESTING, 700, hours=20), cache("android-ndk-Linux-29", PR, 700)],
      [None, "also on testing"])
# Generations are replaced within a ref, by age and not by last use.
check([cache(WIN + "aaaaaaaa", TESTING, created=30), cache(WIN + "bbbbbbbb", TESTING, hours=2)],
      ["older generation", None])
# Another lockfile means another Rust cache, another lane never does.
check([cache("v0-rust-test-Linux-x64-79a6b982-aaaaaaaa", TESTING),
       cache("v0-rust-lint-Linux-x64-79a6b982-aaaaaaaa", TESTING)], [None, None])
# Refs that are gone, and refs nobody used for a while.
check([cache("geo-1", "refs/pull/12/merge"), cache("geo-1", "refs/heads/tmp/gone"),
       cache("geo-1", PR, hours=73), cache("geo-1", "refs/pull/479/merge", hours=71),
       cache("geo-1", BRANCH, hours=25)],
      ["closed PR or deleted branch", "closed PR or deleted branch", "idle", None, "idle"])
check([cache(WIN + "aaaaaaaa", TESTING, created=30),
       cache(WIN.replace("1.100.0", "1.101.0").replace("e8515db5", "f9626ec6") + "bbbbbbbb", TESTING)],
      ["older generation", None])
check([cache("ci-ebpf-obj-" + "a" * 64, TESTING, 1, created=30), cache("ci-ebpf-obj-" + "b" * 64, TESTING, 1)], [None, None])
# Under the cap nothing goes for its size, whatever its budget.
check([cache(WIN + "aaaaaaaa", PR, 500), cache(WIN + "cccccccc", "refs/pull/479/merge", 500),
       cache("v0-rust-smoke-a-aaaaaaaa", TESTING, 900)], [None, None, None])
# Over it, a family over budget pays first, never with the copy on testing.
check([cache("v0-rust-test-x-aaaaaaaa", PR, 300, hours=30), cache(WIN + "aaaaaaaa", TESTING, 500, hours=20),
       cache(WIN + "bbbbbbbb", PR, 140, hours=2), cache(WIN + "cccccccc", "refs/pull/479/merge", 140)],
      [None, None, "over family budget", None], cap=1000 * gc.MIB)
# Hand-run builds share one budget, on testing too.
check([cache("v0-rust-release-windows-x86_64-a-aaaaaaaa", TESTING, 250, hours=5),
       cache("v0-rust-bench-win-client-a-aaaaaaaa", TESTING, 250)], ["over family budget", None], cap=400 * gc.MIB)
# Then whatever only one pull request can use.
check([cache(WIN + "aaaaaaaa", TESTING, 300, hours=20), cache("v0-rust-test-x-aaaaaaaa", PR, 300)],
      [None, "over total cap"], cap=400 * gc.MIB)
# What testing needs stays, with a warning.
check([cache(WIN + "aaaaaaaa", TESTING, 700)], [None], warn=1)
check([cache(WIN + "aaaaaaaa", TESTING, 600)], [None], cap=400 * gc.MIB, warn=1)

assert (sum(mib for _, mib in gc.BUDGETS) + gc.OTHER_BUDGET) * gc.MIB <= CAP, "budgets do not fit the cap"
print("ok")
