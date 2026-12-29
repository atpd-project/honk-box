Changed

- Replanned `honk-box` Cargo features around an adaptive single binary where client and server roles are always compiled and selected by config (`inbounds[]` / `outbounds[]`).
- Defined the 14 user-facing Cargo features (`acme`, `clash_api`, `cloudflared`, `ebpf`, `grpc`, `jemalloc`, `mcp`, `naive_outbound`, `native_api`, `quic`, `reality`, `tailscale`, `v2ray_api`, `wireguard`).
- Switched `honk-box` to opt-in defaults (`default = []`, aligned with sing-box, #363): `jemalloc` and all optional capabilities are explicitly listed per platform in release recipes (including `grpc`), and a bare `cargo build` compiles only the adaptive light-protocol client+server.
- Deleted `server_inbounds`, `server`, `userspace`, `rprx`, and `dns_syslog` (now always on; remove them from `--features`).
- Deleted `native_api_ebpf` (use `--features native_api,ebpf`).
- Dropped the `with_*` feature prefix with no aliases.
- Decoupled `v2ray_api` from `clash_api`, and narrowed `naive_outbound` to gate only the outbound client (naive inbound is always on).
- Restricted `ebpf` to Linux/Android (explicitly enabling it on macOS/Windows produces a compile-time error).
- Updated build feature documentation across `doc/en/`, `doc/zh/`, and `doc/zh-TW/`.
