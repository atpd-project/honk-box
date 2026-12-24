Changed

- `"action": "sniff"` route rules now work on the eBPF gateway. A flow is sniffed only when it reaches such a rule, `sniffer` and `timeout` limit the protocols and the wait, and rules above it do not see the result. Without a sniff rule, sniffing works as before.
- `protocol` in route rules accepts `tls`, `http`, `ssh` and `rdp`, and matches the sniffed protocol of TCP flows.
- An unsupported key on a sniff rule, including `override_destination`, fails loading.
- A fragmented QUIC ClientHello may now span 16 packets and 300 ms, up from 8 packets and 250 ms.
- On the eBPF gateway, `protocol` rules, logical rules and rule sets with names are no longer skipped in the kernel. Before, a later rule or `final` could send such traffic `direct`. Rule sets of names alone are matched in the kernel; the others hand the flow to userspace.
- Clash Direct mode no longer sends traffic `direct` when a rule only userspace can evaluate may block it.
- Changing an inline rule set and reloading now takes effect in the kernel.
