#!/usr/bin/env python3
"""Zero-dependency architecture limits gate for honk-box.

Enforces:
- honk-core production LOC <= 55,000 (soft warning above 50,000)
- honk-core/Cargo.toml contains no forbidden HTTP/UI/eBPF dependencies
- API->core production `honk_core::` reference ceilings (honk-adapter, honk-mcp, honk-native-api, honk-clash-api, honk-sing-api)
- Reports any production .rs file > 1,500 lines (hard fail only with --strict-files)
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CRATES = ROOT / "crates"

HONK_CORE_SOFT = 50_000
HONK_CORE_HARD = 55_000
FILE_LIMIT = 1_500
API_CORE_EDGE_CEILINGS = {
    "honk-adapter": 0,
    "honk-mcp": 0,
    "honk-native-api": 107,
    "honk-clash-api": 36,
    "honk-sing-api": 14,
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


def strip_test_gated_items(cleaned: str) -> str:
    """Drop items gated by #[cfg(test)] or #[cfg(all(..., test, ...))]."""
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
    m = re.search(r"(?m)^#\[cfg\(test\)\]", text) or re.search(
        r"(?m)^#\[cfg\(all\([^)\n]*\btest\b[^)\n]*\)\)\]\s*mod\s+tests\b", text
    )
    return len((text[: m.start()] if m else text).splitlines())


def is_test_source_path(rel_path: pathlib.Path) -> bool:
    return "tests" in rel_path.parts or rel_path.name.endswith("_tests.rs") or rel_path.name == "tests.rs"


def count_api_core_edges(crates_dir: pathlib.Path) -> dict[str, int]:
    counts: dict[str, int] = {}
    for cname in API_CORE_EDGE_CEILINGS:
        src = crates_dir / cname / "src"
        if not src.is_dir():
            continue
        total = 0
        for f in sorted(src.rglob("*.rs")):
            if is_test_source_path(f.relative_to(src)):
                continue
            raw = f.read_text(encoding="utf-8", errors="ignore")
            prod_only = strip_test_gated_items(strip_rust_comments_and_strings(raw))
            total += len(HONK_CORE_REF_RE.findall(prod_only))
        counts[cname] = total
    return counts


def check_api_core_edges(
    crates_dir: pathlib.Path,
    ceilings: dict[str, int] | None = None,
) -> tuple[dict[str, int], list[str]]:
    active_ceilings = API_CORE_EDGE_CEILINGS if ceilings is None else ceilings
    counts = count_api_core_edges(crates_dir)
    errors: list[str] = []
    for cname, ceiling in active_ceilings.items():
        if cname not in counts:
            continue
        actual = counts[cname]
        if actual > ceiling:
            errors.append(
                f"{cname} prod honk_core:: references increased: {actual} > ceiling {ceiling}; "
                "route new capabilities through honk-adapter traits instead"
            )
    return counts, errors


def check_core_deps() -> list[str]:
    toml = (CRATES / "honk-core" / "Cargo.toml").read_text(encoding="utf-8")
    in_deps = False
    errors: list[str] = []
    for raw in toml.splitlines():
        line = raw.split("#", 1)[0].strip()
        if line.startswith("["):
            in_deps = line == "[dependencies]" or line.startswith("[target.") and line.endswith(".dependencies]")
            continue
        if not in_deps or "=" not in line:
            continue
        dep = line.split("=", 1)[0].strip()
        if dep in FORBIDDEN_CORE_DEPS:
            errors.append(f"forbidden dependency in honk-core/Cargo.toml: {dep}")
    return errors


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--strict-files", action="store_true", help="Fail if any prod .rs file > 1500 lines")
    args = parser.parse_args()

    core_prod = 0
    big_files: list[tuple[int, str]] = []

    for cargo in sorted(CRATES.rglob("Cargo.toml")):
        cdir = cargo.parent
        src = cdir / "src"
        if not src.is_dir():
            continue
        cname = str(cdir.relative_to(CRATES))
        for f in src.rglob("*.rs"):
            if is_test_source_path(f.relative_to(src)):
                continue
            n = prod_lines(f.read_text(encoding="utf-8", errors="ignore"))
            if cname == "honk-core":
                core_prod += n
            if n > FILE_LIMIT:
                big_files.append((n, str(f.relative_to(CRATES))))

    errors = check_core_deps()
    print(f"honk-core prod LOC: {core_prod} (soft={HONK_CORE_SOFT}, hard={HONK_CORE_HARD})")
    if core_prod > HONK_CORE_HARD:
        errors.append(f"honk-core prod LOC {core_prod} exceeds hard cap {HONK_CORE_HARD}")
    elif core_prod > HONK_CORE_SOFT:
        print(f"WARN: honk-core prod LOC {core_prod} exceeds soft cap {HONK_CORE_SOFT}")

    edge_counts, edge_errors = check_api_core_edges(CRATES)
    errors.extend(edge_errors)
    summary = ", ".join(
        f"{cname}={edge_counts[cname]}/{API_CORE_EDGE_CEILINGS[cname]}"
        for cname in API_CORE_EDGE_CEILINGS
        if cname in edge_counts
    )
    print(f"API->core prod refs (actual/ceiling): {summary}")

    if big_files:
        print(f"Files > {FILE_LIMIT} prod LOC ({len(big_files)}):")
        for n, rel in sorted(big_files, reverse=True):
            print(f"  {n:5d}  {rel}")
        if args.strict_files:
            errors.append(f"{len(big_files)} production files exceed {FILE_LIMIT} lines")
    else:
        print(f"OK: 0 production files exceed {FILE_LIMIT} lines")

    if errors:
        for e in errors:
            print(f"ERROR: {e}", file=sys.stderr)
        return 1
    print("OK: architecture limits passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
