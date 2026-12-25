Added

- `providers[].override_dialer.domain_resolver` and `domain_resolver` on proxy outbounds pick the DNS server, and optionally the strategy, that looks up proxy server names. Both were refused before. The server must be declared without a proxy `detour`, and is dialed directly for these lookups.
- The userspace engine (Windows, `tun` and server inbounds) now applies `subtag` DNS rules and `use_host` aliases to proxy server names, as the gateway does.
