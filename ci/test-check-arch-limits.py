#!/usr/bin/env python3
"""Unit tests for ci/check-arch-limits.py (counting, test exclusions, file limits, edge and field ratchets)."""

from __future__ import annotations

import importlib.util
import pathlib
import tempfile

SCRIPT = pathlib.Path(__file__).resolve().parent / "check-arch-limits.py"
SPEC = importlib.util.spec_from_file_location("check_arch_limits", SCRIPT)
assert SPEC and SPEC.loader
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)


def test_strip_comments_strings_and_chars() -> None:
    sample = r'''
// honk_core::in_line_comment
/* honk_core::in_block /* nested honk_core::deep */ end */
let s = "honk_core::in_string";
let raw = r#"honk_core::in_raw_string"#;
let braw = br##"honk_core::in_byte_raw"##;
let craw = cr#"honk_core::in_c_raw"#;
let quote = '"';
let slash = '/';
let real = honk_core::real_symbol::Foo;
let esc = '\'';
let hex_q = '\x27'|'"';
let uni_q = ('\u{27}','"');
let second = honk_core::second::Bar;
let z = "end";
let _ = foo!(bar#"x"#);
let third = honk_core::third::Baz;
'''
    cleaned = MOD.strip_rust_comments_and_strings(sample)
    refs = MOD.HONK_CORE_REF_RE.findall(cleaned)
    assert len(refs) == 3, f"expected 3 real refs, got {refs!r} from {cleaned!r}"


def test_strip_test_gated_items_keeps_following_prod_code() -> None:
    sample = '''
let s = r#"
#[cfg(test)]
"#;
struct S {
    #[cfg(test)]
    fault: Option<u8>,
    real: honk_core::field::F,
}

#[cfg(all(unix, feature = "ebpf", test))]
mod tests;

#[cfg(test)]
#[cfg(all(unix, feature = "ebpf", test))]
use honk_core::ignored_import::{X, Y};

use honk_core::prod_after_mod_tests::A;

#[cfg(not(test))]
use honk_core::prod_not_test::B;

#[cfg(any(all(unix, feature = "ebpf"), test))]
use honk_core::prod_any_cfg::P;

#[cfg(test)]
mod inline_tests {
    use honk_core::ignored_inline::C;
    fn inner() { let _ = honk_core::ignored_nested::D; }
}

use honk_core::prod_after_inline_tests::E;
'''
    prod = MOD.strip_test_gated_items(MOD.strip_rust_comments_and_strings(sample))
    refs = MOD.HONK_CORE_REF_RE.findall(prod)
    assert len(refs) == 5, f"expected 5 prod refs (F, A, B, P, E), got {refs!r} from {prod!r}"


def test_is_test_source_path_excludes_test_dirs_and_prefixes() -> None:
    excluded = [
        "tests.rs",
        "foo_tests.rs",
        "tests_proto.rs",
        "tests/helper.rs",
        "control/tests/dns_tcp.rs",
        "ebpf_routing_tests/publication.rs",
        "ebpf_routing_tests/dns_ownership/marks.rs",
        "control/udp_endpoint/source_tests/score.rs",
        "transport/tests_proto/quic_lifecycle.rs",
        "relay/progress_tests/drain.rs",
    ]
    for rel in excluded:
        assert MOD.is_test_source_path(pathlib.Path(rel)), f"expected test path: {rel}"

    included = [
        "lib.rs",
        "control/reload/transaction.rs",
        "attest.rs",
        "latest/mod.rs",
        "contest/state.rs",
        "urltest.rs",
    ]
    for rel in included:
        assert not MOD.is_test_source_path(pathlib.Path(rel)), f"expected prod path: {rel}"


def test_prod_lines_counts_code_after_early_cfg_test_and_ignores_comments_blanks() -> None:
    sample = """
//! Module doc comment (not counted).

#[cfg(test)]
use crate::test_only::{A, B};

// Production code after an early #[cfg(test)] item MUST still be counted.
pub fn alpha() -> u32 {
    let x = 1;
    let y = 2;
    x + y
}

#[cfg(all(unix, feature = "ebpf", test))]
mod tests {
    use super::*;

    #[test]
    fn ignored() {
        assert_eq!(alpha(), 3);
    }
}

pub fn beta() -> u32 {
    alpha() + 1
}
"""
    # Exact production code lines:
    # pub fn alpha() -> u32 {  / let x = 1; / let y = 2; / x + y / }
    # pub fn beta() -> u32 {   / alpha() + 1 / }
    assert MOD.prod_lines(sample) == 8, f"got {MOD.prod_lines(sample)}"

    inner_test_file = """
//! Pure test module gated by inner attribute.
#![cfg(test)]

pub fn helper_in_test_only_file() -> u32 {
    42
}
"""
    assert MOD.prod_lines(inner_test_file) == 0, f"got {MOD.prod_lines(inner_test_file)}"


def test_file_size_check_fails_on_oversized_file_growth_and_stale_exception() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        crates = pathlib.Path(tmp) / "crates"
        core_src = crates / "honk-core" / "src"
        (core_src / "ebpf_routing_tests").mkdir(parents=True)
        (crates / "honk-core" / "Cargo.toml").write_text('[package]\nname = "honk-core"\n', encoding="utf-8")

        # 1. Large file inside `ebpf_routing_tests/` must NOT count toward honk-core or file limits.
        (core_src / "ebpf_routing_tests" / "huge.rs").write_text(
            "".join(f"fn t{i}() {{}}\n" for i in range(50)), encoding="utf-8"
        )
        # 2. Production file with early #[cfg(test)] followed by 12 prod lines (limit = 10 -> MUST fail).
        (core_src / "early_cfg.rs").write_text(
            "#[cfg(test)]\nuse crate::mock::M;\n" + "".join(f"pub fn f{i}() {{}}\n" for i in range(12)),
            encoding="utf-8",
        )
        # 3. Small file with 4 prod lines.
        (core_src / "small.rs").write_text(
            "".join(f"pub fn s{i}() {{}}\n" for i in range(4)), encoding="utf-8"
        )

        core_prod, file_sloc = MOD.scan_prod_sloc(crates)
        assert core_prod == 16, f"expected 12 + 4 = 16 (ignoring ebpf_routing_tests), got {core_prod}"
        assert "honk-core/src/ebpf_routing_tests/huge.rs" not in file_sloc

        # Without exception, early_cfg.rs (12 > 10) must fail.
        oversized, errors = MOD.check_file_sizes(file_sloc, file_limit=10, exceptions={})
        assert len(oversized) == 1 and oversized[0][:2] == (12, "honk-core/src/early_cfg.rs"), oversized
        assert len(errors) == 1 and "12 > 10" in errors[0], errors

        # With exact ratcheted exception = 12, check passes.
        _, errors = MOD.check_file_sizes(
            file_sloc, file_limit=10, exceptions={"honk-core/src/early_cfg.rs": 12}
        )
        assert not errors, errors

        # Growing 1 line above the ratcheted exception (12 > 11) must fail.
        _, errors = MOD.check_file_sizes(
            file_sloc, file_limit=10, exceptions={"honk-core/src/early_cfg.rs": 11}
        )
        assert len(errors) == 1 and "12 > 11" in errors[0], errors

        # Stale exception for a file already <= limit (or missing) must fail.
        _, errors = MOD.check_file_sizes(
            file_sloc,
            file_limit=10,
            exceptions={
                "honk-core/src/early_cfg.rs": 12,
                "honk-core/src/small.rs": 12,
                "honk-core/src/missing.rs": 12,
            },
        )
        assert len(errors) == 2 and all("stale" in e for e in errors), errors


def test_ratchet_counts_prod_only_and_fails_above_ceiling() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        # Place crates inside a parent directory named `tests` to ensure relative-path matching.
        crates = pathlib.Path(tmp) / "tests" / "crates"
        native_src = crates / "honk-native-api" / "src"
        native_src.mkdir(parents=True)
        (native_src / "lib.rs").write_text(
            """
#[cfg(test)]
mod tests;
use honk_core::one::A;
// honk_core::ignored_comment::B
#[cfg(test)]
mod inline_tests {
    use honk_core::ignored_test::C;
}
use honk_core::two::D;
""",
            encoding="utf-8",
        )
        tests_dir = native_src / "tests"
        tests_dir.mkdir()
        (tests_dir / "helper.rs").write_text(
            "use honk_core::ignored_dir_test::E;\n", encoding="utf-8"
        )
        (native_src / "foo_tests.rs").write_text(
            "use honk_core::ignored_suffix_test::F;\n", encoding="utf-8"
        )

        counts, errors = MOD.check_api_core_edges(crates, {"honk-native-api": 2})
        assert counts == {"honk-native-api": 2}, counts
        assert not errors, errors

        _, errors = MOD.check_api_core_edges(crates, {"honk-native-api": 1})
        assert len(errors) == 1 and "2 > ceiling 1" in errors[0], errors


def test_reverse_dep_edge_ratchet_counts_prod_only_and_fails_above_ceiling() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        crates = pathlib.Path(tmp) / "crates"
        dns_src = crates / "honk-dns" / "src"
        (dns_src / "transport" / "tests_proto").mkdir(parents=True)
        (dns_src / "lib.rs").write_text(
            """
#[cfg(test)]
use honk_outbound::ignored_cfg_test::A;

use honk_outbound::real_one::B;
// honk_outbound::ignored_comment::C
let _ = honk_outbound::real_two::D;
""",
            encoding="utf-8",
        )
        (dns_src / "transport" / "tests_proto.rs").write_text(
            "use honk_outbound::ignored_prefix_file::E;\n", encoding="utf-8"
        )
        (dns_src / "transport" / "tests_proto" / "sub.rs").write_text(
            "use honk_outbound::ignored_prefix_dir::F;\n", encoding="utf-8"
        )

        counts, errors = MOD.check_reverse_dep_edges(crates, {("honk-dns", "honk_outbound"): 2})
        assert counts == {("honk-dns", "honk_outbound"): 2}, counts
        assert not errors, errors

        _, errors = MOD.check_reverse_dep_edges(crates, {("honk-dns", "honk_outbound"): 1})
        assert len(errors) == 1 and "2 > ceiling 1" in errors[0], errors


def test_control_plane_field_ceiling_counts_cfg_fields_and_fails_closed() -> None:
    sample = """
pub struct ControlPlane {
    pub(crate) core: Arc<Core>,
    /// not_a_field: text
    r#type: DnsState,
    #[cfg(test)]
    hook: Option<
        Box<dyn Fn()>,
    >,
}
pub struct Other {
    ignored: u8,
}
"""
    assert MOD.check_control_plane_fields(sample, 3) == (3, [])
    count, errors = MOD.check_control_plane_fields(sample, 2)
    assert count == 3 and "3 top-level fields > ceiling 2" in errors[0], errors
    for broken in ("pub struct Renamed {\n    a: u8,\n}\n", "pub struct ControlPlane {\n}\n"):
        _, errors = MOD.check_control_plane_fields(broken, 3)
        assert len(errors) == 1 and "cannot count" in errors[0], errors


def main() -> int:
    test_strip_comments_strings_and_chars()
    test_strip_test_gated_items_keeps_following_prod_code()
    test_is_test_source_path_excludes_test_dirs_and_prefixes()
    test_prod_lines_counts_code_after_early_cfg_test_and_ignores_comments_blanks()
    test_file_size_check_fails_on_oversized_file_growth_and_stale_exception()
    test_ratchet_counts_prod_only_and_fails_above_ceiling()
    test_reverse_dep_edge_ratchet_counts_prod_only_and_fails_above_ceiling()
    test_control_plane_field_ceiling_counts_cfg_fields_and_fails_closed()
    print("check-arch-limits tests: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
