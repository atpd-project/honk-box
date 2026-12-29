Changed

- Split `crates/honk-core/src/tailscale/mod.rs` by domain into `transport.rs` (`CoreTailscaleTransport`, `dial_routed`), `inbound.rs` (`CoreInboundForwarder`, UDP NAT), and `mod.rs` (`TailscaleManager`, snapshots, identity helpers) with unchanged public API and behavior.
