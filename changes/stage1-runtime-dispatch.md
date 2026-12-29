Changed

- Dispatch `honk-box` at runtime between the portable `BoxRuntime` daemon (when the validated configuration has no `ebpf` inbound) and the eBPF datapath (when an `ebpf` inbound is present), unifying pre-dispatch validation, CLI TUN synthesis, feature admission, and backend selection across builds.
- Reject configurations declaring multiple `ebpf` inbounds during validation (`duplicate-ebpf-inbound`) instead of silently overwriting earlier entries.
