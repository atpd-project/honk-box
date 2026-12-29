Changed

- Replaced the standalone Windows CLI `--tun` bridge in `crates/honk-box/src/tun.rs` with pure synthesis into `InboundConfig::Tun` via `crates/honk-config/src/inbound/cli_tun.rs` (`synthesize_cli_tun`, `effective_tun_excluded_ifaces`, `CliTunOptions`, `CLI_TUN_TAG = "honk-cli-tun"`), applied uniformly across startup, reload, and validation entrypoints.
- Synthesized `--tun` defaults to `interface_name = "honk"`, `address = ["198.18.0.1/24"]`, `mtu = 9000`, `auto_route = strict_route = --auto-route`, reusing a single compatible explicit TUN with its original tag and rejecting zero/multiple matches or tag collisions before device/route setup; `--tun-dns` remains resolver-only.
- Moved `--tun --auto-route` bypass server IP collection to a startup-only snapshot (`collect_bypass_server_ips` -> `honk_inbound::tun::set_startup_bypass_ips`), excluded from `S`, `E`, config hash, and `restart_required_fields`.
- Deleted `crates/honk-box/src/tun.rs` (179 lines) after moving runtime hosting to `honk_inbound::tun::start` and `honk_core::box_runtime::InboundComponent` with bounded 8s close drain, `clear_bootstrap_cache()`, and `keep_running` restart on device loss.
