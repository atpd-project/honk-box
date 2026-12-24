Changed

- Without `dns.servers`, honk asks the system's nameservers instead of `223.5.5.5`. Android keeps `223.5.5.5`.
- On Linux, a `local` DNS server forwards every query type to the system's nameservers and keeps their response codes.
- DNS answers are cached for their own TTL, which counts down on a hit. Failure codes other than `NXDOMAIN` are not cached.
- Expired DNS answers are served during an upstream failure only with `dns.optimistic` or a non-zero `dns.cache.stale_reply_ttl`.
- A DNS server group without `strategy` asks all members at once. `dns.cache_capacity` below `1024` becomes `1024`.
