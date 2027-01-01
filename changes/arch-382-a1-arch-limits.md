Changed

- Fix `ci/check-arch-limits.py` production SLOC counting to exclude `*_tests/` / `tests_*` test modules and count production code after early `#[cfg(test)]` items, recalibrate `honk-core` soft/hard limits (`45,000`/`48,000`), add ratcheted legacy file-size exceptions for `bindings.rs` (`1,676`) and `sing_box.rs` (`1,649`), add reverse-dependency edge ceilings for #382, and wire `ci/test-check-arch-limits.py` into CI (#382 A1).
