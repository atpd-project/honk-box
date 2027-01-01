Changed

- Move DNS atomic statistics (`stats.rs` and `stats/snapshot.rs`) down from `honk-dns` to `honk-adapter::dns_stats`, keeping `honk_dns::stats` as a re-export (no changes to `honk-ebpf-runtime`, whose imports move in B6), switching `honk-provider` to `honk_adapter::dns_stats`, removing `honk-dns` from `honk-provider`'s `[dependencies]`, and lowering the `honk-provider -> honk_dns::` ceiling from `1` to `0` (#382 B2).
