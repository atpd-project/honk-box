Fixed

- Gateway server inbounds honour Clash and Native mode overrides and resolve direct and IP-only outbounds through configured DNS instead of unmarked host DNS.
- `TrustTunnel` and `packetaddr` UDP outbounds honour configured DNS rules without falling back to bootstrap resolution.
- Userspace UDP domain targets match domain routing rules before resolving DNS locally.
