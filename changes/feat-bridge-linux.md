Added

- On Linux and rooted Android, a TUN flow that the rules send to a `bridge` outbound leaves as the packets the application sent, so TCP and `ping` work end to end. This needs root or `CAP_NET_ADMIN` and a kernel with nftables. Without them, or behind a firewall that drops forwarded packets, the flow connects directly.
- A `bridge` outbound accepts `bridge_name`, `iproute2_table_index` and `iproute2_rule_index`, and configurations with a `bridge` outbound load without a warning on systems that forward packets.
- A TUN flow that the rules send to a `bridge` outbound is refused if its destination is an address of the host itself.
