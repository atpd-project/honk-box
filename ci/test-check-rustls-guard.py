#!/usr/bin/env python3
"""Unit tests for ci/check-rustls-guard.py (#394)."""

from __future__ import annotations

import importlib.util
import pathlib

SCRIPT = pathlib.Path(__file__).resolve().parent / "check-rustls-guard.py"
SPEC = importlib.util.spec_from_file_location("check_rustls_guard", SCRIPT)
assert SPEC and SPEC.loader
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)


def test_allows_only_instant_acme_when_enabled() -> None:
    sample = """
0rustls v0.23.46
1hyper-rustls v0.27.11
2instant-acme v0.8.6
3honk-service v0.1.0 (/repo/crates/honk-service)
4honk-core v0.1.0 (/repo/crates/honk-core)
5honk-box v0.1.0 (/repo/crates/honk-box)
1instant-acme v0.8.6 (*)
1rustls-platform-verifier v0.7.1
2hyper-rustls v0.27.11 (*)
1tokio-rustls v0.26.6
2hyper-rustls v0.27.11 (*)
"""
    assert MOD.find_disallowed_paths(sample, allow_instant_acme=True) == []
    strict_bad = MOD.find_disallowed_paths(sample, allow_instant_acme=False)
    assert strict_bad, "strict no-acme mode must reject instant-acme rustls"


def test_rejects_quinn_reintroducing_rustls() -> None:
    sample = """
0rustls v0.23.46
1hyper-rustls v0.27.11
2instant-acme v0.8.6
3honk-service v0.1.0 (/repo/crates/honk-service)
1quinn v0.11.12 (https://github.com/atpd-project/honk-quinn)
2honk-transport v0.1.0 (/repo/crates/honk-transport)
3honk-box v0.1.0 (/repo/crates/honk-box)
1quinn-proto v0.11.19 (https://github.com/atpd-project/honk-quinn)
2quinn v0.11.12 (*)
1rustls-platform-verifier v0.7.1
2quinn-proto v0.11.19 (*)
"""
    bad = MOD.find_disallowed_paths(sample, allow_instant_acme=True)
    assert any("quinn" in msg for msg in bad), bad
    assert any("quinn-proto" in msg for msg in bad), bad


def test_rejects_reqwest_reintroducing_rustls() -> None:
    sample = """
0rustls v0.23.46
1hyper-rustls v0.27.11
2reqwest v0.13.0
3honk-core v0.1.0 (/repo/crates/honk-core)
4honk-box v0.1.0 (/repo/crates/honk-box)
"""
    bad = MOD.find_disallowed_paths(sample, allow_instant_acme=True)
    assert any("reqwest" in msg for msg in bad), bad


def test_rejects_direct_hyper_rustls_outside_instant_acme() -> None:
    sample = """
0rustls v0.23.46
1hyper-rustls v0.27.11
2instant-acme v0.8.6
3honk-service v0.1.0 (/repo/crates/honk-service)
2honk-provider v0.1.0 (/repo/crates/honk-provider)
3honk-box v0.1.0 (/repo/crates/honk-box)
"""
    bad = MOD.find_disallowed_paths(sample, allow_instant_acme=True)
    assert any("honk-provider" in msg for msg in bad), bad


def test_rejects_arbitrary_new_crate_pulling_rustls() -> None:
    sample = """
0rustls v0.23.46
1tokio-rustls v0.26.6
2some-new-client v1.0.0
3honk-core v0.1.0 (/repo/crates/honk-core)
"""
    bad = MOD.find_disallowed_paths(sample, allow_instant_acme=True)
    assert any("some-new-client" in msg for msg in bad), bad


def test_allows_empty_output() -> None:
    assert MOD.find_disallowed_paths("", allow_instant_acme=True) == []
    assert MOD.find_disallowed_paths("", allow_instant_acme=False) == []


def main() -> int:
    test_allows_only_instant_acme_when_enabled()
    test_rejects_quinn_reintroducing_rustls()
    test_rejects_reqwest_reintroducing_rustls()
    test_rejects_direct_hyper_rustls_outside_instant_acme()
    test_rejects_arbitrary_new_crate_pulling_rustls()
    test_allows_empty_output()
    print("check-rustls-guard unit tests: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
