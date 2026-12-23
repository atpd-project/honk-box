Fixed

- An outbound with `tls.reality.enabled: true` but no public key is rejected instead of connecting with plain TLS. The same holds for the REALITY settings of an XHTTP download peer.
- Groups in the userspace router (Windows) keep their `direct` and `block` members. Before, these were dropped, so a selector defaulting to `block` sent traffic to its first server.
- A group can list a `direct` or `block` outbound by its own tag, also as `default` or `final`.
- The userspace router warns at startup when TUN is combined with domain rules. TUN traffic carries only IP addresses, so those conditions never match it, and negated ones always do.
- A `tun` inbound with `dns_hijack` logs a warning that the setting is not implemented.
