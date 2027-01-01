Changed

- Extract standalone `honk-observe` crate (`vocab`, `rules`, `catalog` identity/revision, and bounded `flows` store/records/producer) out of `honk-dns` with zero `honk-dns`, `honk-group`, or `honk-core` dependencies; retain DNS-internal and `honk-group`-typed helpers plus `pub use` shims in `honk-dns` (zero edits to `honk-ebpf-runtime`), migrate `honk-native-api` directly onto `honk-observe`, and ratchet `honk-native-api -> honk_core::` from `107` to `65` (#382 D1).
