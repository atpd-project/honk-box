Changed

- `hosts` and `rcode` DNS servers answer queries; rules and `dns.final` can name them. They used to fail loading.
- `dns.strategy` `prefer_ipv4` and `prefer_ipv6` only order the addresses honk itself uses. They no longer empty a client's answer for the other family.
- `ipv4_only` and `ipv6_only` hide the other family's address hints in HTTPS and SVCB answers.
