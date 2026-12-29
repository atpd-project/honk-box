Changed

- Replanned `honk-box` Cargo features around an adaptive single binary where client and server roles are always compiled and selected by config (`inbounds[]` / `outbounds[]`).
- Defined the 13 user-facing Cargo features (`acme`, `clash_api`, `cloudflared`, `ebpf`, `grpc`, `jemalloc`, `mcp`, `naive_outbound`, `quic`, `reality`, `tailscale`, `v2ray_api`, `wireguard`); temporary `core = ["ebpf"]` was removed in 4e (use `--features ebpf`).
- Switched `honk-box` to opt-in defaults (`default = []`, aligned with sing-box, #363): `jemalloc` and all optional capabilities are explicitly listed per platform in release recipes (including `grpc` and the Windows server recipe), and a bare `cargo build` compiles only the adaptive light-protocol client+server.
- Deleted `native_api` as a Cargo feature (now always on in `honk-box` / `honk-core`; listener remains off until `experimental.native_api.enabled` is set).
- Deleted `server_inbounds`, `server`, `userspace`, `rprx`, and `dns_syslog` (now always on; remove them from `--features`).
- Deleted `native_api_ebpf` (use `--features ebpf`).
- Dropped the `with_*` feature prefix with no aliases.
- Updated feature gating and fail-closed behavior (#363): `mcp` gates both stdio and HTTP `POST /mcp`; `acme` and `clash_api` (any non-default field under `experimental.clash_api`) fail closed when disabled; `quic` gates Hysteria2/TUIC inbound+outbound, DoQ/DoH3, and TrustTunnel/XHTTP H3 inbounds; `grpc` gates both outbound and inbound gRPC with no lite fallback; `reality` is cfg-only while BoringSSL uTLS fingerprints remain always available; `wireguard` gates both WireGuard and MASQUE outbound/endpoint; `jemalloc` is Unix-only (compile-time error on non-Unix); `v2ray_api` is decoupled from `clash_api` in both userspace and Unix eBPF gateway.
- Narrowed `naive_outbound` to gate only the outbound client (naive inbound is always on).
- Restricted `ebpf` to Linux/Android (explicitly enabling it on macOS/Windows produces a compile-time error).
- Updated build feature documentation across `doc/en/`, `doc/zh/`, and `doc/zh-TW/`, and synced stale feature references in `AGENTS.md`.
