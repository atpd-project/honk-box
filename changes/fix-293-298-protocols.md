Fixed

- VLESS inbounds unwrap and add the `xtls-rprx-vision` padding for XUDP too. Without it, UDP of a client that uses the flow got no answer. (#293)
- A VLESS inbound refuses the `xtls-rprx-vision` flow for XUDP when the user does not have it, as it does for TCP.
- `trusttunnel` inbounds accept UDP over HTTP/3, and their UDP replies no longer start with an extra zero byte that other clients took for data. Upgrade both ends together: a new client reads that byte of an old honk server as data. (#297)
- A `trusttunnel` node keeps its session when the server refuses one connection.
- XHTTP inbounds over HTTP/2 pass the end of a `stream-up` upload on, so a request that ends with a TCP half-close gets its reply. The reference now names the transports that cannot carry a half-close: AnyTLS, and XHTTP in `packet-up` mode. (#296, #298)
- A VLESS inbound tells the target when a client that uses `xtls-rprx-vision` ends its upload while its data is still padded. The target's connection used to stay open.
