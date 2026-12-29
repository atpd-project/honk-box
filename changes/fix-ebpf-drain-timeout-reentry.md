Fixed

- Skip blocking eBPF re-drain and slot lock wait in `EbpfDatapathHandle::finalize_shutdown` after `EBPF_DRAIN_TIMEOUT` expires so shutdown stays bounded while keeping second-signal escalation intact, and add concurrent real-handle drain/finalize and timeout tests (`crates/honk-core/src/runtime/ebpf_component.rs`).
