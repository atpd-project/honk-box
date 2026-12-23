# Local Patches to `vendor/tun-rs`

- **Upstream crate**: [`tun-rs`](https://crates.io/crates/tun-rs)
- **Pinned baseline**: `2.8.16` (referenced via `[patch.crates-io]` in the workspace root `Cargo.toml`)
- **Upstream license**: Apache-2.0

## Summary of Local Modifications

1. **Windows Wintun lock-free guard & TX/RX path tuning**: reduces lock contention and per-packet allocation overhead on high-throughput Windows TUN links.
2. **Checksum fusion / offload helpers**: avoids redundant L3/L4 checksum passes when paired with `honk-netstack`.

Before upgrading `vendor/tun-rs` to a newer upstream release, inspect `git log -- vendor/tun-rs` to replay or drop each local modification cleanly.
