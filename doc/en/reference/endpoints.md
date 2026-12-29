# Endpoints (`endpoints[]`)

`endpoints[]` configures bidirectional L3 tunnel endpoints managed by `honk-endpoint` (`Endpoint` trait + `EndpointManager` three-stage startup/rollback), aligned with `sing-box` endpoint semantics.

## `masque` (alias: `masque-server`)

RFC 9484 `CONNECT-IP` HTTP/3 server endpoint supporting hub-and-spoke networking: multiple `honk` or `sing-box` clients connect over QUIC/HTTP/3, receive unique tunnel IPs, and reach either routed destinations or each other's assigned tunnel IPs through the hub.

> For P2P mesh, NAT traversal, or automatic peer discovery, use `tailscale` or `wireguard` instead.

### Example

```json
{
  "endpoints": [
    {
      "tag": "mq_hub",
      "type": "masque-server",
      "listen": "::",
      "listen_port": 443,
      "address": ["172.16.0.1/24", "fd00::1/64"],
      "advertise_routes": ["0.0.0.0/0", "::/0"],
      "path": "/",
      "tls": {
        "certificate_path": "/etc/honk/cert.pem",
        "key_path": "/etc/honk/key.pem"
      },
      "users": [
        {
          "username": "node-a",
          "password": "change-me-a",
          "address": ["172.16.0.2/32", "fd00::2/128"]
        },
        {
          "username": "node-b",
          "password": "change-me-b"
        }
      ]
    }
  ]
}
```

### Key Fields

| Field | Description |
| --- | --- |
| `tag` | Unique endpoint identifier. |
| `type` | `masque` or `masque-server`. |
| `listen` / `listen_port` | UDP listen address and port. |
| `address` | At most one IPv4 prefix and one IPv6 prefix. The server reserves the configured host IP (or first host when a network address is given); clients receive pinned or dynamic leases released on disconnect. |
| `advertise_routes` | CIDR prefixes advertised via `ROUTE_ADVERTISEMENT` and enforced on inbound client packets. Defaults to `0.0.0.0/0` and `::/0` when authentication is configured; anonymous servers (no `users` and no `username`/`password`) must explicitly restrict `advertise_routes` to non-default prefixes. |
| `allow_peer_forward` | Allow hub-and-spoke L3 forwarding between connected clients (default `true`). Set `false` to isolate clients. |
| `path` | Optional HTTP `:path` constraint for `CONNECT-IP` requests. |
| `tls.certificate_path` / `tls.key_path` | Required PEM certificate and private key for HTTP/3. A relative path is looked up below `data_dir` first, then in the working directory. |
| `users[]` | Basic auth users (non-empty `username` without `:`, non-empty `password`, optional non-overlapping pinned `address[]` inside `address` excluding server/network/broadcast IPs, and optional `allowed_routes[]` authorizing non-overlapping client-advertised routes). Repeated failed Basic auth attempts are rate-limited per source IP (`429` + `Retry-After`). Anonymous mode is rejected when default/full routes (`0.0.0.0/0` or `::/0`) are advertised. |
| `mtu` | Tunnel MTU (`1280..=9000`, default `1280`). |
