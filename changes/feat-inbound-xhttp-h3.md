Added

- Server-side VLESS inbounds with `transport: xhttp` and TLS ALPN containing `"h3"` now also accept XHTTP over HTTP/3 (QUIC) on the same UDP port, supporting both `stream-one` and split (`stream-up`/`packet-up`) sessions.
