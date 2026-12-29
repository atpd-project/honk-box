Changed

- Unified userspace and Unix eBPF gateway engines onto a single cross-platform `EngineCore` and two-phase `Reloadable` `BoxRuntime`, with overlap-safe listener and endpoint port handover, bounded `AddrInUse` retries, and `CommittedDegraded` reporting.
- Added cross-platform `honk_platform::secure_fs` (Windows protected SID DACLs, reparse-point rejection, high-offset sentinel file locks, and atomic file replacement) so `StateDb` persistence and `SubscriptionSupervisor` work across Unix and Windows, while making `honk_core::observe` portable and isolating kernel trace dictionaries under `native_api_ebpf`.
- Enabled routing directly to bare proxy nodes in eBPF mode via compact `S1` synthetic single-node BPF slots, with `S1_SYNTHETIC_GROUP_LIMIT` redacted diagnostics, cold-UDP reuse fences, and fail-closed `Block` degradation for awaiting or removed subscription targets.
- Made userspace config reload, file persistence (`replace_source` and `reload_file`), and mode mutations daemon-owned so client disconnects mid-operation never leave in-memory state and disk out of sync.
