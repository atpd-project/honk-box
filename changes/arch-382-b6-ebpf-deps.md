Internal

- `honk-ebpf-runtime` no longer depends on `honk-dns` or `honk-group`: it takes statistics, trace records and address families from the crates below, and the control plane answers its two questions about a group. No behaviour change (#382 B6).
