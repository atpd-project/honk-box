Changed

- DNS rules accept `ip_version`, `network`, `port` and logical rules (`"type": "logical"`).
- The DNS rule action `reject` accepts `rcode` and `"method": "drop"`, and answers `REFUSED` by default; `dns.default_reject_rcode` changes the default. `predefined` answers an `rcode` without records.
- `inbound` and `process_name` in a DNS rule fail loading with the reason, because a DNS query carries neither.
- With `ipv4_only` or `ipv6_only`, a query for the other address family gets an empty successful answer again, not `REFUSED`.
