# Tailscale configuration reference

An `endpoints` entry with `"type": "tailscale"` configures a pure-Rust, zero-TUN Tailscale or Headscale client instance in JSON; its `tag` names the instance. Each declared instance joins a tailnet completely inside honk userspace (`honk-tailscale`: `ts2021` Noise-over-H2 control, DERP relay, STUN/Disco hole-punching, hybrid ML-KEM-768 / classical WireGuard, and a sharded safe-Rust userspace netstack) without creating a kernel `tailscale0` TUN device or modifying host routes.

`honk-box` is an adaptive binary: client and server roles are always compiled (the former `server` and `server_inbounds` features have been removed), and all inbound types run alongside a Tailscale endpoint when the opt-in `tailscale` feature is enabled (explicitly included in release recipes). honk validates endpoints and inbounds before it touches `dae0` or any eBPF state.

The Windows release includes Tailscale. It prints the login URL in its console log and keeps the node's identity in `data_dir`. Its native API has no Tailscale routes, so changing `exit_node` needs a restart. With a TUN that takes the default route, the engine's sockets use the physical network adapter and move within 10 seconds when the host changes networks; a peer behind a second adapter may then stay on a DERP relay. Groups pass over an endpoint that is not logged in, but not one whose exit node is offline. To reach the tailnet, route its addresses and names to the endpoint, for example `{ "ip_cidr": ["100.64.0.0/10", "fd7a:115c:a1e0::/48"], "outbound": "<tag>" }`.

## Example

```json
{
  "endpoints": [
    {
      "type": "tailscale",
      "tag": "ts-home",
      "control_url": "https://controlplane.tailscale.com",
      "auth_key": "tskey-auth-...",
      "hostname": "honk-router",
      "ephemeral": false,
      "accept_routes": true,
      "exit_node": "exit-jp",
      "advertise_exit_node": false,
      "advertise_routes": [],
      "advertise_tags": [
        "tag:honk",
        "tag:router"
      ],
      "detour": "direct"
    }
  ],
  "dns": {
    "servers": [
      {
        "tag": "alidns",
        "type": "udp",
        "server": "223.5.5.5",
        "server_port": 53
      },
      {
        "tag": "ts_dns",
        "type": "tailscale",
        "server": "ts-home"
      }
    ],
    "rules": [
      {
        "domain_suffix": [
          "example-tailnet.ts.net"
        ],
        "server": "ts_dns"
      }
    ],
    "final": "alidns"
  },
  "route": {
    "rules": [
      {
        "ip_cidr": [
          "100.64.0.0/10",
          "fd7a:115c:a1e0::/48"
        ],
        "outbound": "ts-home"
      },
      {
        "domain_suffix": [
          "example-tailnet.ts.net"
        ],
        "outbound": "ts-home"
      }
    ]
  }
}
```

## Fields

| Key | Default | Meaning |
| --- | --- | --- |
| `control_url` | `'https://controlplane.tailscale.com'` | Coordination server base URL (`http://` or `https://`). Set to your Headscale URL when self-hosting. |
| `auth_key` | `omitted` (`none`) | Pre-authentication key (`tskey-auth-...`). When omitted on an unauthenticated node, honk logs the interactive `AuthURL` at startup without blocking proxy traffic. |
| `hostname` | `omitted` (`<host>-<name>`) | Machine hostname registered with the coordination server. |
| `ephemeral` | `false` | When `true`, keys are generated ephemerally in memory per run instead of persisted in `honk.db` (`tailscale_state`), and the node registers as ephemeral. |
| `accept_routes` | `false` | Accept peer-advertised non-default subnet routes into the instance's `AllowedIPs` table. |
| `exit_node` | `omitted` (`none`) | Optional peer IP (`100.x.y.z` / `fd7a:...`), MagicDNS FQDN, or short hostname selected as Exit Node (`0.0.0.0/0` / `::/0`). It must name exactly one peer that advertises a default route: a short name shared by several peers selects none. Default routes from other peers are always rejected, and dials that need the exit node fail immediately while it is offline. Cannot be combined with `advertise_exit_node`. |
| `advertise_exit_node` | `false` | Advertise default exit routes (`0.0.0.0/0`, `::/0`) to tailnet peers and forward their traffic (see [Inbound forwarding](#inbound-forwarding)). Cannot be combined with `exit_node`. |
| `advertise_routes` | `omitted` (`[]`) | Subnet CIDRs (JSON array) advertised to tailnet peers (`Hostinfo.RoutableIPs`) and forwarded for them (see [Inbound forwarding](#inbound-forwarding)). |
| `advertise_tags` | `omitted` (`[]`) | Tailscale ACL tags (JSON array) (`tag:<name>`) requested in `Hostinfo.RequestTags` during registration and map negotiation. Up to 64 unique tags, max 128 bytes each. |
| `detour` | `omitted` (`direct`) | Optional outbound tag (`direct`, a `node`, or a `group`) for TS2021 control and DERP TCP dialing. Direct UDP STUN/Disco underlay sockets are suppressed when non-direct so traffic stays inside the proxy chain. |

All Tailscale endpoint fields are **restart-required** on reload (`SIGHUP` or Native API): route, group, and DNS-rule reloads leave running Tailscale engines, WireGuard sessions, and persistent `honk.db` keys intact. Dynamic `exit_node` selection and key re-authentication are also available without restarting via the [Tailscale Native API](./api.md#tailscale-status-x-honk) and [`honk-box api tailscale`](./cli.md#api-tailscale-formerly-tailscale) (the former `honk-tool tailscale`, merged into the sole `honk-box` binary).

## Outbound and fail-closed semantics

- Each Tailscale endpoint registers a reserved synthetic outbound sharing its `tag` (for example `ts-home`).
- The `tag` must not duplicate any node, group, `direct`, `block`, or another Tailscale endpoint.
- Route rules (`"outbound": "ts-home"`) and groups that name it in `outbounds` can target it directly; wildcard/unfiltered groups do not sweep it in.
- **Fail-closed startup**: control registration runs asynchronously so non-Tailscale traffic starts immediately, while dials and probes targeting `ts-home` fail closed until `SelfNode` and peer `MapResponse` state are installed. A dropped control connection does not stop the tailnet: established peers stay usable while honk reconnects, and dials fail closed again only when control refuses the node's registration.
- **Socket mark isolation**: all TS2021, DERP, STUN, and WireGuard transport sockets carry honk's `bypass_mark()` (`global.so_mark_from_dae`) so eBPF never re-captures tailnet underlay packets.
- **Identity persistence & key rotation**: persistent machine, node, and Disco X25519 keys are stored in `<data_dir>/state/honk.db` (`tailscale_state`). sing-box's `state_directory` puts the keys of one instance in `<state_directory>/state/honk.db` instead; a relative path is below `data_dir`. honk copies the keys from `data_dir` when the directory has none for the instance yet, so the node stays logged in. Changing the directory again, or removing the option, moves no keys: move `state/honk.db` yourself or log in again. It does not read the state files that sing-box or `tailscaled` wrote. When the coordination server reports `NodeKeyExpired` or approaches `SelfNode.KeyExpiry` (and on manual `reauth`), honk rotates `NodeKey`, submits `OldNodeKey` during TS2021 re-registration, updates active WireGuard/DERP sessions, and persists the rotated identity when `!ephemeral`.
- **Observability & runtime control**: when `native_api` is enabled, [`GET /api/v1/x-honk/tailscale`](./api.md#tailscale-status-x-honk) exposes live readiness, pending `AuthURL`, self IPs, STUN-observed endpoints, and peer DERP/direct routes; `PUT /api/v1/x-honk/tailscale/{name}/exit-node` and `POST /api/v1/x-honk/tailscale/{name}/reauth` mutate `exit_node` or trigger key rotation at runtime.

## Inbound forwarding

When `advertise_exit_node` or `advertise_routes` is set, peers can send traffic through this node:

- **Tailnet ACLs**: honk enforces the packet filter from the coordination server (`MapResponse.PacketFilter` / `PacketFilters`) on every new inbound TCP connection and UDP flow. Until control sends a filter, inbound flows are denied.
- **Routing rules**: a forwarded TCP connection is routed like other honk traffic: `route.rules`, `must`/`block`, groups and proxies apply, matched on destination (the peer's source address is not available to rules). Forwarded UDP is sent only when the rules choose `direct`; UDP routed to a proxy or group is dropped.
- **Never forwarded**: loopback, unspecified, link-local, multicast/broadcast, IPv4-mapped IPv6 and honk's internal `fd00:686f:6e6b::/64`, whatever is advertised. Peers cannot reach the router's own loopback services, such as the Clash or Native API.
- Traffic addressed to this node's own tailnet IP is not forwarded to host services.
- Limits: 1024 concurrent forwarded TCP connections per instance; 512 UDP flows, idle-expired after 60 s in either direction.

## MagicDNS

Declare a `dns.servers` entry with `"type": "tailscale"` and `"endpoint": "<name>"` (see the [DNS reference](./dns.md#server-types-and-defaults)) and send the tailnet's names to it with `{ "preferred_by": "<server tag>", "server": "<server tag>" }` in `dns.rules`, or match the MagicDNS suffix (for example `example-tailnet.ts.net`) or short hostnames yourself. The upstream answers for this node and its peers, and returns NXDOMAIN only for unknown names under its own suffix; any other name, including other tailnets' `*.ts.net` and public Funnel hosts, fails with SERVFAIL, so do not route all of `ts.net` to it. MagicDNS runs purely against in-memory control map state—no host `/etc/resolv.conf` modifications—and feeds resolved `100.64.0.0/10` / `fd7a:115c:a1e0::/48` addresses into eBPF `DomainRouting` projection.

## Current scope and non-goals

### Intentional non-goals

- **No host TUN or OS DNS takeover**: honk never creates kernel `tailscale0` interfaces, modifies host routing tables, or rewrites `/etc/resolv.conf`. Both outbound (`exit_node`) and inbound (`advertise_exit_node` / `advertise_routes`) forwarding run inside honk userspace.

### Not yet implemented

- **Runtime `advertise_*` / instance topology mutations**: dynamically adding/removing Tailscale endpoints or modifying `advertise_exit_node` / `advertise_routes` / `advertise_tags` without restarting is not implemented (endpoint fields remain `restart-required`; runtime switching covers `exit_node` and `reauth`).
- **Capability ACLs and host-service exposure**: the control `PacketFilter` / `PacketFilters` is enforced (see [Inbound forwarding](#inbound-forwarding)), but `cap:` selectors and peer capability grants match nothing. Inbound services targeting the honk host's own tailnet IP, Taildrop, Tailscale SSH, Serve, and Funnel are not implemented.
- **Web UI panels**: external web UI panels live outside this repository.
- **Live upstream Tailscale/Headscale E2E tests**: CI verifies loopback TS2021/DERP/STUN, `gotatun` + `stack_go`, `exit_node`/inbound forwarding, key rotation, Android, and eBPF VMs offline; live coordination-server interop remains unautomated.

See the [Tailscale architecture design](../design/tailscale.md) for control-plane, WireGuard, sharded netstack, and security-boundary details.
