#!/usr/bin/env python3
"""Unit tests for the API->core direct-edge freeze in ci/check-arch-limits.py."""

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


def main() -> int:
    test_strip_comments_strings_and_chars()
    test_strip_test_gated_items_keeps_following_prod_code()
    test_ratchet_counts_prod_only_and_fails_above_ceiling()
    print("check-arch-limits API->core edge tests: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
