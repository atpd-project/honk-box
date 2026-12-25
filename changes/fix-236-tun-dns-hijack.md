Fixed

- A `tun` inbound now answers DNS through honk's DNS servers. Before, no query was hijacked, so on Windows apps used whatever addresses the network's own DNS returned.
- `dns_hijack` on a `tun` inbound and route rules with `"action": "hijack-dns"` take effect. They were ignored.
- With a TUN, honk's own system lookups go to the system's other DNS servers and do not loop through the TUN.
- With `auto_redirect`, a userspace `tun` inbound answers IPv4 UDP port 53 of clients on the network. The redirect no longer breaks IPv6 DNS.
