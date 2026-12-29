Internal

- Removed crate-level `#![cfg_attr(not(all(unix, feature = "ebpf")), allow(dead_code))]` from `honk-core` and `honk-native-api`, tightening `#[cfg(...)]` gates across both crates and narrowing justified schema/pool allows to item or module scope.
- Updated `ci/check-arch-limits.py` to recognize `#[cfg(all(..., test))] mod tests` when counting production lines.
