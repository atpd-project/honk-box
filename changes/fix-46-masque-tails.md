Security

- Reject anonymous `masque` server endpoints that advertise default/full routes (`0.0.0.0/0` or `::/0`), require non-empty credentials without `:`, and reject pinned user addresses that collide with the server/network/broadcast IP or overlap other pinned entries.
- Add bounded-memory per-IP Basic authentication rate limiting (`429` + `Retry-After`) with throttled warning logs to `masque` server endpoints.
