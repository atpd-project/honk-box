Changed

- Cached a pre-built immutable `Arc<FlowSnapshot>` on `EngineStateHandles` (refreshed atomically on `publish_sync_view`, `set_os_resolver`, `set_outbound_override`, `set_native`, and epoch-validated against `ModeState` and `Observation` catalog updates) and made `FlowStateSource::snapshot()` synchronous, eliminating `#[async_trait]` `Box<dyn Future>` heap allocations and the 11-lock fanout on every snapshot read (#394).
- Reused a single `Arc<FlowSnapshot>` across `FlowRouter` connection setup (`prepare_with` → `sniff_plan_with` → `tcp_flow`/`udp_flow`/`bridge_flow` → `decide_flow_with`), added an atomic `is_current` fast path to `upgrade_stale`, and wired `handle_dns` directly to `FlowStateSource::dns_handles()` to bypass `FlowSnapshot` on every DNS query (#394).
