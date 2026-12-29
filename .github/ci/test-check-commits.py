#!/usr/bin/env python3
"""Unit tests for `.github/ci/check-commits.py`."""

from __future__ import annotations

import importlib.util
import pathlib
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).with_name("check-commits.py")
SPEC = importlib.util.spec_from_file_location("check_commits", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)


class CheckCommitsTest(unittest.TestCase):
    def test_valid_subjects_pass(self) -> None:
        valid = [
            "feat(core): unify EngineCore and FlowRouter",
            "fix(inbound,vless): bound Vision handoff buffer",
            "perf(netstack): lock-free direct TX path",
            "ci(commits): enforce linear conventional commits",
            "docs(en): document commit and PR standards",
            "revert(tun): drop Windows TxPool floor bump",
            "feat(proto-vless)!: drop legacy header mode",
        ]
        for subject in valid:
            errors, ctype = MOD.validate_subject(subject)
            self.assertEqual(errors, [], f"unexpected error for {subject!r}: {errors}")
            self.assertIsNotNone(ctype)

    def test_rejects_merge_subject_and_multi_parent(self) -> None:
        errors, _ = MOD.validate_subject("Merge pull request #375 from atpd-project/ci")
        self.assertTrue(errors)
        commit_errors = MOD.validate_commit(
            "123456789abcdef",
            ["aaa", "bbb"],
            "feat(core): disguised merge",
            ["crates/honk-core/src/lib.rs"],
        )
        self.assertTrue(any("merge commit" in e for e in commit_errors))

    def test_rejects_draft_markers_length_period_and_bad_type(self) -> None:
        bad = [
            "wip(core): save progress",
            "fix(core): tmp debug print",
            "chore(ci): backup before squash",
            "feat(core): trailing period.",
            "unknown(core): invalid commit type",
            "feat(core): " + "a" * 70,
            "fix(core): ok",
        ]
        for subject in bad:
            errors, _ = MOD.validate_subject(subject)
            self.assertTrue(errors, f"expected rejection for {subject!r}")

    def test_rejects_docs_touching_rust_sources(self) -> None:
        errors = MOD.validate_commit(
            "abcdef123456789",
            ["111"],
            "docs(core): update comments",
            ["README.md", "crates/honk-core/src/lib.rs"],
        )
        self.assertTrue(any("must not modify Rust sources" in e for e in errors))

    def test_rejects_transient_state_and_root_logs(self) -> None:
        for dirty in ["state/honk.db", "honk-debug.log"]:
            errors = MOD.validate_commit(
                "abcdef123456789",
                ["111"],
                "chore(core): accidental state commit",
                [dirty],
            )
            self.assertTrue(any("transient runtime artifacts" in e for e in errors))

    def test_message_file_cli_ignores_comments(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            msg = pathlib.Path(td) / "COMMIT_EDITMSG"
            msg.write_text("# comment\n\nfeat(box): clean subject\n\nBody line.\n", encoding="utf-8")
            self.assertEqual(MOD.main(["--message-file", str(msg)]), 0)

            msg.write_text("wip: forgot to squash\n", encoding="utf-8")
            self.assertEqual(MOD.main(["--message-file", str(msg)]), 1)


if __name__ == "__main__":
    unittest.main()
