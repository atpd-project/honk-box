Changed

- Protocol crates under `crates/protocol/honk-proto-*` now include upstream/spec identifiers as SemVer build metadata (e.g. `0.1.0+v26.11.9`, `0.1.0+v2.14.1`, `0.1.0+v154.0.8037.49-5`), so `cargo build` directly displays upstream versions alongside each crate during compilation.
