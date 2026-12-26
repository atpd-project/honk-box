Changed

- `trusttunnel` nodes carry UDP, over HTTP/2 and HTTP/3, so groups and rules now choose them for UDP. Set `"network": "tcp"` on a node whose server has no `_udp2` support. (#297)
