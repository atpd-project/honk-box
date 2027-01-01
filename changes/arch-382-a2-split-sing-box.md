Changed

- Split `crates/honk-provider/src/subscription/json/sing_box.rs` (1,649 prod SLOC) via a pure move of shared packet-network, multiplex/UoT, stream-transport, TLS/REALITY, and QUIC option parsers into `sing_box/options.rs`, bringing both files below the 1,500-SLOC limit and removing the legacy exception from `ci/check-arch-limits.py` (#382 A2).
