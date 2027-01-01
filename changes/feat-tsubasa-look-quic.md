Added

- Tsubasa: a node with `look: quic` and a site name in `sni` opens its session like Chrome 159 opens an HTTP/3 connection to that site. The handshake takes one round trip and is post-quantum. It works with one path only for now: `paths` above 1, `server_ports`, `also` and `obfs` are refused next to it.
- Tsubasa: an inbound answers such sessions by itself, without a setting. It does not stand in for a real site yet: whoever probes it with something else gets no answer, which a website would give.
