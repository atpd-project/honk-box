Internal

- Gate the `TestRouter::shared_outbounds` and `dns_resolver` test helpers (and the `DnsResolver` import) behind `feature = "tailscale"`, matching their only callers, so builds without the tailscale feature no longer warn about dead code.
