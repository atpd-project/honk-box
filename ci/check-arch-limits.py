#!/usr/bin/env python3
"""Zero-dependency architecture limits gate for honk-box.

Enforces:
- honk-core production SLOC <= 48,000 (soft warning above 45,000)
- honk-core/Cargo.toml contains no forbidden HTTP/UI/eBPF dependencies
- API->core production `honk_core::` reference ceilings
- Reverse-dependency production reference ceilings (#382)
- Top-level field ceiling of `ControlPlane` (#493)
- Production .rs file <= 1,500 SLOC (with ratcheted legacy exceptions; hard fail with --strict-files)
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CRATES = ROOT / "crates"

# Production SLOC (non-blank, non-comment lines outside test files and #[cfg(test)] items).
HONK_CORE_SOFT = 45_000
HONK_CORE_HARD = 48_000
FILE_LIMIT = 1_500

# Top-level fields of `ControlPlane`, lowered by each slice of #493.
CONTROL_PLANE_FIELD_CEILING = 12

# Files still above FILE_LIMIT, each ratcheted at its current SLOC.
FILE_LIMIT_EXCEPTIONS: dict[str, int] = {}

API_CORE_EDGE_CEILINGS: dict[str, int] = {
    "honk-adapter": 0,
    "honk-mcp": 0,
    "honk-native-api": 21,
    "honk-sing-api": 14,
}

# Reverse-dependency production reference ceilings (#382 §3.2).
# Each B-series PR lowers the edge(s) it removes in the same PR.
REVERSE_DEP_EDGE_CEILINGS: dict[tuple[str, str], int] = {
    ("honk-dns", "honk_outbound"): 0,
    ("honk-dns", "honk_group"): 0,
    ("honk-inbound", "honk_outbound"): 0,
    ("honk-ebpf-runtime", "honk_dns"): 0,
    ("honk-ebpf-runtime", "honk_group"): 0,
    ("honk-provider", "honk_outbound"): 5,
    ("honk-provider", "honk_group"): 2,
    ("honk-provider", "honk_dns"): 0,
    ("honk-provider", "honk_ebpf_runtime"): 1,
    ("honk-service", "honk_inbound"): 0,
}

HONK_CORE_REF_RE = re.compile(r"\bhonk_core::")
FORBIDDEN_CORE_DEPS = {
    "axum",
    "tower",
    "tower-http",
    "subtle",
    "hmac",
    "serde_path_to_error",
    "flate2",
    "brotli",
    "zip",
    "jsonschema",
    "aya",
    "aya-obj",
    "aya-log",
}


def _is_ident_char(ch: str) -> bool:
    return ch.isalnum() or ch == "_"


def strip_rust_comments_and_strings(text: str) -> str:
    """Strip Rust comments, string literals, and char literals while keeping newlines intact."""
    out: list[str] = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c == "/" and i + 1 < n and text[i + 1] == "/":
            while i < n and text[i] != "\n":
                i += 1
            continue
        if c == "/" and i + 1 < n and text[i + 1] == "*":
            depth = 1
            i += 2
            while i < n and depth > 0:
                if text[i] == "/" and i + 1 < n and text[i + 1] == "*":
                    depth += 1
                    i += 2
                elif text[i] == "*" and i + 1 < n and text[i + 1] == "/":
                    depth -= 1
                    i += 2
                else:
                    if text[i] == "\n":
                        out.append("\n")
                    i += 1
            out.append(" ")
            continue
        at_word_start = i == 0 or not _is_ident_char(text[i - 1])
        if at_word_start and c == "r" and i + 1 < n and text[i + 1] in ("#", '"'):
            j = i + 1
            hashes = 0
            while j < n and text[j] == "#":
                hashes += 1
                j += 1
            if j < n and text[j] == '"':
                end_tok = '"' + "#" * hashes
                k = text.find(end_tok, j + 1)
                if k != -1:
                    out.append("\n" * text[i : k + len(end_tok)].count("\n"))
                    out.append('""')
                    i = k + len(end_tok)
                    continue
        if at_word_start and c in ("b", "c") and i + 1 < n and text[i + 1] == "r":
            j = i + 2
            hashes = 0
            while j < n and text[j] == "#":
                hashes += 1
                j += 1
            if j < n and text[j] == '"':
                end_tok = '"' + "#" * hashes
                k = text.find(end_tok, j + 1)
                if k != -1:
                    out.append("\n" * text[i : k + len(end_tok)].count("\n"))
                    out.append('""')
                    i = k + len(end_tok)
                    continue
        if c == "'" and i + 1 < n:
            if text[i + 1] == "\\":
                j = i + 2
                # Handle \xHH, \u{...}, and single-char escapes (e.g. \', \\, \n, \0).
                if j < n and text[j] == "x" and j + 3 < n and text[j + 3] == "'":
                    out.append("''")
                    i = j + 4
                    continue
                if j < n and text[j] == "u" and j + 1 < n and text[j + 1] == "{":
                    close_brace = text.find("}", j + 2)
                    if close_brace != -1 and close_brace + 1 < n and text[close_brace + 1] == "'":
                        out.append("''")
                        i = close_brace + 2
                        continue
                if j + 1 < n and text[j + 1] == "'":
                    out.append("''")
                    i = j + 2
                    continue
            elif i + 2 < n and text[i + 2] == "'" and text[i + 1] != "\n":
                out.append("''")
                i += 3
                continue
        if c == '"':
            i += 1
            while i < n:
                if text[i] == "\\" and i + 1 < n:
                    if text[i + 1] == "\n":
                        out.append("\n")
                    i += 2
                    continue
                if text[i] == "\n":
                    out.append("\n")
                if text[i] == '"':
                    i += 1
                    break
                i += 1
            out.append('""')
            continue
        out.append(c)
        i += 1
    return "".join(out)


def _match_delimited(text: str, start: int, open_ch: str, close_ch: str) -> int:
    depth = 0
    i, n = start, len(text)
    while i < n:
        ch = text[i]
        if ch == open_ch:
            depth += 1
        elif ch == close_ch:
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return n - 1


def _split_top_level_args(args: str) -> list[str]:
    parts: list[str] = []
    start = 0
    depth = 0
    for idx, ch in enumerate(args):
        if ch in ("(", "[", "{"):
            depth += 1
        elif ch in (")", "]", "}"):
            depth = max(0, depth - 1)
        elif ch == "," and depth == 0:
            parts.append(args[start:idx].strip())
            start = idx + 1
    parts.append(args[start:].strip())
    return parts


def _cfg_attr_is_test_gated(attr_body: str) -> bool:
    stripped = attr_body.strip()
    if not stripped.startswith("cfg"):
        return False
    rest = stripped[3:].lstrip()
    if not rest.startswith("("):
        return False
    end = _match_delimited(rest, 0, "(", ")")
    args = rest[1:end].strip()
    if args == "test":
        return True
    if args.startswith("all") and args[3:].lstrip().startswith("("):
        inner_start = args.index("(")
        inner_end = _match_delimited(args, inner_start, "(", ")")
        if inner_end == len(args) - 1:
            return "test" in _split_top_level_args(args[inner_start + 1 : inner_end])
    return False


def _has_inner_test_gate(cleaned: str) -> bool:
    """Return True if the file starts with an inner `#![cfg(test)]` / `#![cfg(all(..., test))]`."""
    i, n = 0, len(cleaned)
    while i < n:
        while i < n and cleaned[i].isspace():
            i += 1
        if i + 2 < n and cleaned[i] == "#" and cleaned[i + 1] == "!" and cleaned[i + 2] == "[":
            attr_end = _match_delimited(cleaned, i + 2, "[", "]")
            if _cfg_attr_is_test_gated(cleaned[i + 3 : attr_end]):
                return True
            i = attr_end + 1
            continue
        break
    return False


def strip_test_gated_items(cleaned: str) -> str:
    """Drop items gated by #[cfg(test)] or #[cfg(all(..., test, ...))]."""
    if _has_inner_test_gate(cleaned):
        return ""
    out: list[str] = []
    i, n = 0, len(cleaned)
    while i < n:
        if cleaned[i] == "#" and i + 1 < n and cleaned[i + 1] == "[":
            attr_end = _match_delimited(cleaned, i + 1, "[", "]")
            attr_body = cleaned[i + 2 : attr_end]
            if _cfg_attr_is_test_gated(attr_body):
                j = attr_end + 1
                # Skip any stacked attributes on the same item.
                while True:
                    while j < n and cleaned[j].isspace():
                        if cleaned[j] == "\n":
                            out.append("\n")
                        j += 1
                    if j + 1 < n and cleaned[j] == "#" and cleaned[j + 1] == "[":
                        next_end = _match_delimited(cleaned, j + 1, "[", "]")
                        out.append("\n" * cleaned[j : next_end + 1].count("\n"))
                        j = next_end + 1
                        continue
                    break
                # Skip the gated item itself: field/variant (,), statement/import (;), or block ({...}).
                last_non_ws = ""
                while j < n:
                    ch = cleaned[j]
                    if ch == "\n":
                        out.append("\n")
                    if ch in ("(", "["):
                        close = ")" if ch == "(" else "]"
                        pair_end = _match_delimited(cleaned, j, ch, close)
                        out.append("\n" * cleaned[j : pair_end + 1].count("\n"))
                        j = pair_end + 1
                        last_non_ws = close
                        continue
                    if ch == "{":
                        block_end = _match_delimited(cleaned, j, "{", "}")
                        out.append("\n" * cleaned[j : block_end + 1].count("\n"))
                        j = block_end + 1
                        # `use foo::{a, b};` continues to `;` after its brace group.
                        if last_non_ws == ":":
                            last_non_ws = "}"
                            continue
                        break
                    if ch in (",", ";"):
                        j += 1
                        break
                    if not ch.isspace():
                        last_non_ws = ch
                    j += 1
                out.append(" ")
                i = j
                continue
        out.append(cleaned[i])
        i += 1
    return "".join(out)


def prod_lines(text: str) -> int:
    """Count non-blank, non-comment production lines, skipping all #[cfg(test)] items."""
    prod_only = strip_test_gated_items(strip_rust_comments_and_strings(text))
    return sum(1 for line in prod_only.splitlines() if line.strip())


def is_test_source_path(rel_path: pathlib.Path) -> bool:
    """Return True for test-only directories and files under a crate's `src/`."""
    for part in rel_path.parts[:-1]:
        if part == "tests" or part.endswith("_tests") or part.startswith("tests_"):
            return True
    name = rel_path.name
    return name == "tests.rs" or name.endswith("_tests.rs") or name.startswith("tests_")


def count_crate_ref_edges(
    crates_dir: pathlib.Path,
    edges: dict[tuple[str, str], int],
) -> dict[tuple[str, str], int]:
    """Count production `<target_mod>::` references for each `(src_crate, target_mod)` pair."""
    by_crate: dict[str, list[tuple[str, re.Pattern[str]]]] = {}
    for src_crate, target_mod in edges:
        by_crate.setdefault(src_crate, []).append(
            (target_mod, re.compile(rf"\b{re.escape(target_mod)}::"))
        )

    counts: dict[tuple[str, str], int] = {}
    for src_crate, targets in by_crate.items():
        src = crates_dir / src_crate / "src"
        if not src.is_dir():
            continue
        totals = {target_mod: 0 for target_mod, _ in targets}
        for f in sorted(src.rglob("*.rs")):
            if is_test_source_path(f.relative_to(src)):
                continue
            raw = f.read_text(encoding="utf-8", errors="ignore")
            prod_only = strip_test_gated_items(strip_rust_comments_and_strings(raw))
            for target_mod, rx in targets:
                totals[target_mod] += len(rx.findall(prod_only))
        for target_mod, total in totals.items():
            counts[(src_crate, target_mod)] = total
    return counts


def count_api_core_edges(crates_dir: pathlib.Path) -> dict[str, int]:
    raw_counts = count_crate_ref_edges(
        crates_dir, {(cname, "honk_core"): cap for cname, cap in API_CORE_EDGE_CEILINGS.items()}
    )
    return {cname: count for (cname, _), count in raw_counts.items()}


def check_api_core_edges(
    crates_dir: pathlib.Path,
    ceilings: dict[str, int] | None = None,
) -> tuple[dict[str, int], list[str]]:
    active_ceilings = API_CORE_EDGE_CEILINGS if ceilings is None else ceilings
    counts = count_crate_ref_edges(
        crates_dir, {(cname, "honk_core"): cap for cname, cap in active_ceilings.items()}
    )
    flat = {cname: count for (cname, _), count in counts.items()}
    errors: list[str] = []
    for cname, ceiling in active_ceilings.items():
        if cname not in flat:
            continue
        actual = flat[cname]
        if actual > ceiling:
            errors.append(
                f"{cname} prod honk_core:: references increased: {actual} > ceiling {ceiling}; "
                "route new capabilities through honk-adapter traits instead"
            )
    return flat, errors


def check_reverse_dep_edges(
    crates_dir: pathlib.Path,
    ceilings: dict[tuple[str, str], int] | None = None,
) -> tuple[dict[tuple[str, str], int], list[str]]:
    active_ceilings = REVERSE_DEP_EDGE_CEILINGS if ceilings is None else ceilings
    counts = count_crate_ref_edges(crates_dir, active_ceilings)
    errors: list[str] = []
    for edge, ceiling in active_ceilings.items():
        if edge not in counts:
            continue
        actual = counts[edge]
        if actual > ceiling:
            src_crate, target_mod = edge
            errors.append(
                f"{src_crate} prod {target_mod}:: references increased: {actual} > ceiling {ceiling}"
            )
    return counts, errors


def scan_prod_sloc(
    crates_dir: pathlib.Path,
) -> tuple[int, dict[str, int]]:
    """Return `(honk_core_prod_sloc, {rel_path_from_crates: sloc})` for all production .rs files."""
    core_prod = 0
    file_sloc: dict[str, int] = {}
    for cargo in sorted(crates_dir.rglob("Cargo.toml")):
        cdir = cargo.parent
        src = cdir / "src"
        if not src.is_dir():
            continue
        cname = str(cdir.relative_to(crates_dir))
        for f in sorted(src.rglob("*.rs")):
            if is_test_source_path(f.relative_to(src)):
                continue
            n = prod_lines(f.read_text(encoding="utf-8", errors="ignore"))
            rel = f.relative_to(crates_dir).as_posix()
            file_sloc[rel] = n
            if cname == "honk-core":
                core_prod += n
    return core_prod, file_sloc


def check_file_sizes(
    file_sloc: dict[str, int],
    *,
    file_limit: int = FILE_LIMIT,
    exceptions: dict[str, int] | None = None,
) -> tuple[list[tuple[int, str, int]], list[str]]:
    """Check per-file SLOC against `file_limit` and ratcheted `exceptions`.

    Returns `(oversized_list, errors)` where `oversized_list` contains `(sloc, rel_path, cap)`
    for every file above `file_limit`.
    """
    active_exceptions = FILE_LIMIT_EXCEPTIONS if exceptions is None else exceptions
    oversized: list[tuple[int, str, int]] = []
    errors: list[str] = []

    for rel, n in sorted(file_sloc.items()):
        cap = active_exceptions.get(rel, file_limit)
        if n > file_limit:
            oversized.append((n, rel, cap))
        if n > cap:
            errors.append(f"{rel} exceeds production SLOC limit: {n} > {cap}")

    for rel, cap in sorted(active_exceptions.items()):
        actual = file_sloc.get(rel)
        if actual is None:
            errors.append(f"stale FILE_LIMIT_EXCEPTIONS entry (file missing): {rel}")
        elif actual <= file_limit:
            errors.append(
                f"stale FILE_LIMIT_EXCEPTIONS entry ({actual} <= {file_limit}, remove it): {rel}"
            )
        elif cap <= file_limit:
            errors.append(f"redundant FILE_LIMIT_EXCEPTIONS entry ({cap} <= {file_limit}): {rel}")

    return sorted(oversized, reverse=True), errors


def check_control_plane_fields(
    text: str, ceiling: int = CONTROL_PLANE_FIELD_CEILING
) -> tuple[int, list[str]]:
    """Count the top-level fields of `ControlPlane`, including those behind `#[cfg]`."""
    clean = strip_rust_comments_and_strings(text)
    body = re.search(r"^pub struct ControlPlane \{\n(.*?)^\}", clean, re.M | re.S)
    count = len(re.findall(r"^ {4}(?:pub(?:\([^)]*\))? )?(?:r#)?\w+:", body[1], re.M)) if body else 0
    if count == 0:
        return 0, ["cannot count the fields of `pub struct ControlPlane`; fix this check"]
    if count > ceiling:
        return count, [
            f"ControlPlane has {count} top-level fields > ceiling {ceiling}; "
            "put new state in one of its groups (control/state.rs)"
        ]
    return count, []


def check_core_deps() -> list[str]:
    toml = (CRATES / "honk-core" / "Cargo.toml").read_text(encoding="utf-8")
    in_deps = False
    errors: list[str] = []
    for raw in toml.splitlines():
        line = raw.split("#", 1)[0].strip()
        if line.startswith("["):
            in_deps = line == "[dependencies]" or (
                line.startswith("[target.") and line.endswith(".dependencies]")
            )
            continue
        if not in_deps or "=" not in line:
            continue
        dep = line.split("=", 1)[0].strip()
        if dep in FORBIDDEN_CORE_DEPS:
            errors.append(f"forbidden dependency in honk-core/Cargo.toml: {dep}")
    return errors


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--strict-files",
        action="store_true",
        help="Fail if any prod .rs file exceeds FILE_LIMIT (or its ratcheted exception)",
    )
    args = parser.parse_args()

    core_prod, file_sloc = scan_prod_sloc(CRATES)
    errors = check_core_deps()
    print(f"honk-core prod SLOC: {core_prod} (soft={HONK_CORE_SOFT}, hard={HONK_CORE_HARD})")
    if core_prod > HONK_CORE_HARD:
        errors.append(f"honk-core prod SLOC {core_prod} exceeds hard cap {HONK_CORE_HARD}")
    elif core_prod > HONK_CORE_SOFT:
        print(f"WARN: honk-core prod SLOC {core_prod} exceeds soft cap {HONK_CORE_SOFT}")

    edge_counts, edge_errors = check_api_core_edges(CRATES)
    errors.extend(edge_errors)
    summary = ", ".join(
        f"{cname}={edge_counts[cname]}/{API_CORE_EDGE_CEILINGS[cname]}"
        for cname in API_CORE_EDGE_CEILINGS
        if cname in edge_counts
    )
    print(f"API->core prod refs (actual/ceiling): {summary}")

    rev_counts, rev_errors = check_reverse_dep_edges(CRATES)
    errors.extend(rev_errors)
    rev_summary = ", ".join(
        f"{src}->{dst}={rev_counts[(src, dst)]}/{cap}"
        for (src, dst), cap in REVERSE_DEP_EDGE_CEILINGS.items()
        if (src, dst) in rev_counts
    )
    print(f"Reverse-dep prod refs (actual/ceiling): {rev_summary}")

    control_mod = CRATES / "honk-core" / "src" / "control" / "mod.rs"
    fields, field_errors = check_control_plane_fields(control_mod.read_text(encoding="utf-8"))
    errors.extend(field_errors)
    print(f"ControlPlane top-level fields: {fields}/{CONTROL_PLANE_FIELD_CEILING}")

    oversized, file_errors = check_file_sizes(file_sloc)
    if oversized:
        print(f"Files > {FILE_LIMIT} prod SLOC ({len(oversized)}):")
        for n, rel, cap in oversized:
            tag = f" (ratcheted exception <= {cap})" if rel in FILE_LIMIT_EXCEPTIONS else ""
            print(f"  {n:5d}  {rel}{tag}")
    else:
        print(f"OK: 0 production files exceed {FILE_LIMIT} SLOC")
    if args.strict_files:
        errors.extend(file_errors)

    if errors:
        for e in errors:
            print(f"ERROR: {e}", file=sys.stderr)
        return 1
    print("OK: architecture limits passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
