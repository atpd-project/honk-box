Fixed

- `domain_regex` route rules now match the lowercased domain, as rule sets and sing-box do, so a name sent in capitals no longer misses its rule.
- Remote `rule_set` and subscription redirect checks now also refuse `localhost`, `*.localhost`, and CGNAT (`100.64.0.0/10`) literal hosts.
- `PacketSnifferPool::failed_dcids` and `sessions` now enforce per-shard caps with oldest-entry eviction even when all entries are unexpired.
- QUIC Initial ClientHellos carrying ECH (`0xfe0d`) now set `domain_is_ech` on UDP gateway flows while continuing to suppress outer SNI.
