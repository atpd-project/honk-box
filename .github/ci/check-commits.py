#!/usr/bin/env python3
"""Enforce linear Conventional Commit hygiene for honk-box.

Shared by both `.githooks/commit-msg` (`--message-file`) and GitHub Actions
(`.github/workflows/ci.yml`, `--range <base>..<head>`).
"""

from __future__ import annotations

import argparse
import pathlib
import re
import subprocess
import sys

MAX_SUBJECT_LEN = 72
ALLOWED_TYPES = (
    "feat",
    "fix",
    "perf",
    "refactor",
    "build",
    "ci",
    "test",
    "docs",
    "chore",
    "style",
    "bench",
    "revert",
)

SUBJECT_RE = re.compile(
    r"^(?P<type>" + "|".join(ALLOWED_TYPES) + r")"
    r"(?:\((?P<scope>[a-z0-9][a-z0-9,/_.-]*)\))?"
    r"(?P<breaking>!)?: "
    r"(?P<desc>\S.*)$"
)
FORBIDDEN_WORD_RE = re.compile(r"\b(wip|tmp|temp|fixup|squash|backup)\b", re.IGNORECASE)
MERGE_PREFIX_RE = re.compile(r"^Merge\b", re.IGNORECASE)


def extract_subject_from_message(text: str) -> str:
    """Return the first non-empty, non-comment line of a commit message."""
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        return line
    return ""


def validate_subject(subject: str) -> tuple[list[str], str | None]:
    """Validate a commit subject line. Returns (errors, commit_type)."""
    errors: list[str] = []
    if not subject:
        return ["commit subject is empty"], None

    if MERGE_PREFIX_RE.match(subject):
        errors.append("merge commits are forbidden; rebase or squash onto the target branch")
        return errors, None

    if len(subject) > MAX_SUBJECT_LEN:
        errors.append(f"subject length {len(subject)} exceeds {MAX_SUBJECT_LEN} characters")

    if subject.endswith("."):
        errors.append("subject must not end with a trailing period")

    forbidden = FORBIDDEN_WORD_RE.search(subject)
    if forbidden:
        errors.append(
            f"forbidden draft marker '{forbidden.group(1)}' in subject; squash before pushing"
        )

    match = SUBJECT_RE.match(subject)
    if not match:
        errors.append(
            "subject must match `<type>(<scope>): <imperative summary>` with type in "
            + "/".join(ALLOWED_TYPES)
        )
        return errors, None

    desc = match.group("desc")
    if len(desc) < 4:
        errors.append("subject description is too short (minimum 4 characters)")

    return errors, match.group("type")


def validate_commit(
    sha: str, parents: list[str], subject: str, changed_files: list[str]
) -> list[str]:
    """Validate one git commit (subject, linearity, and file-scope boundaries)."""
    errors: list[str] = []
    if len(parents) > 1:
        errors.append("merge commit detected (multiple parents); linear history is required")

    subj_errors, commit_type = validate_subject(subject)
    errors.extend(subj_errors)

    if commit_type == "docs":
        rust_files = [
            f for f in changed_files if f.startswith("crates/") and f.endswith(".rs")
        ]
        if rust_files:
            sample = ", ".join(rust_files[:3])
            errors.append(f"`docs` commit must not modify Rust sources ({sample})")

    dirty_files = [
        f
        for f in changed_files
        if f.startswith("state/") or ("/" not in f and f.endswith(".log"))
    ]
    if dirty_files:
        sample = ", ".join(dirty_files[:3])
        errors.append(f"commit includes transient runtime artifacts ({sample})")

    return [f"{sha[:9]} ({subject!r}): {err}" for err in errors]


def check_range(rev_range: str, cwd: str | None = None) -> list[str]:
    """Validate all commits in a git rev-range (e.g. `base..head`)."""
    raw = subprocess.check_output(
        ["git", "log", "--format=%H%x1f%P%x1f%s", rev_range],
        cwd=cwd,
        text=True,
    )
    all_errors: list[str] = []
    for line in raw.splitlines():
        if not line.strip():
            continue
        sha, parent_str, subject = line.split("\x1f", 2)
        parents = parent_str.split() if parent_str.strip() else []
        files = subprocess.check_output(
            ["git", "diff-tree", "--no-commit-id", "--name-only", "-r", "--root", sha],
            cwd=cwd,
            text=True,
        ).splitlines()
        all_errors.extend(validate_commit(sha, parents, subject, files))
    return all_errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Validate honk-box commit hygiene.")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--range", dest="rev_range", help="Git revision range, e.g. BASE..HEAD")
    group.add_argument("--message-file", type=pathlib.Path, help="Path to commit message file")
    args = parser.parse_args(argv)

    if args.message_file is not None:
        text = args.message_file.read_text(encoding="utf-8", errors="replace")
        subject = extract_subject_from_message(text)
        errors, _ = validate_subject(subject)
        if errors:
            print("Commit message rejected by .github/ci/check-commits.py:", file=sys.stderr)
            for err in errors:
                print(f"  - {err}", file=sys.stderr)
            print(
                "See CONTRIBUTING.md#commit-and-pr-standards for examples.",
                file=sys.stderr,
            )
            return 1
        return 0

    errors = check_range(args.rev_range)
    if errors:
        print(f"Commit hygiene check failed for {args.rev_range}:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        print(
            "Fix with `git rebase -i` (squash draft/fixup commits, drop merges, fix titles). "
            "See CONTRIBUTING.md#commit-and-pr-standards.",
            file=sys.stderr,
        )
        return 1

    count = subprocess.check_output(
        ["git", "rev-list", "--count", args.rev_range], text=True
    ).strip()
    print(f"Commit hygiene OK: {count} commit(s) in {args.rev_range}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
