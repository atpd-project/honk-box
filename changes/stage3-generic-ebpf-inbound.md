Changed

- Unify the single-instance `ebpf` inbound into `InboundComponent` via cycle-free `InboundHandle` / `InboundFactory` traits and `GatewayEbpfFactory` (removing `EbpfInboundStub` and `InboundServer`'s silent skip), with idempotent `EbpfDatapathHandle` teardown, `EBPF_DRAIN_TIMEOUT` (25s) plus second-`SIGINT`/`SIGTERM` escalation, shared `EbpfInboundConfig::structural_eq` (`dial_mode`-only hot-reload), and `"inbounds.ebpf"` add/remove/modify restart guards. No config schema change. (#358)
