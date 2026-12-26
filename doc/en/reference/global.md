# Global configuration reference

The legacy top-level `global` object and flat `vpn_*` fields have been removed. Process-wide settings now live in three JSON sections matching the current `honk-config` schema:

- **`log`** (`LogConfig`) — log level, output file, timestamps, and RFC 5424 DNS syslog audit.
- **`inbounds[type="ebpf"]`** (`EbpfInboundConfig`) — Linux kernel eBPF gateway settings: interfaces, transparent listener port/marks, NFQUEUE staging, dial mode, and nested `vpn_server_bypass`.
- **`experimental.runtime`** (`ExperimentalRuntimeConfig`) — cross-platform runtime tuning: `data_dir`, subscription persistence, health-check targets/intervals, timeouts, warm-up counts, dial budget, shutdown grace, and global TLS fragmentation. See the [experimental reference](./experimental.md#runtime).

The legacy `.dae` DSL parser has been removed; configuration is JSON (see the [configuration guide](../configuration.md)).

## Example

```json
{
  "log": {
    "level": "info",
    "output": "honk.log",
    "timestamp": true
  },
  "inbounds": [
    {
      "type": "ebpf",
      "tag": "ebpf-in",
      "lan_interface": ["br0"],
      "wan_interface": ["auto"],
      "tproxy_port": 12345,
      "routing_mark": 0,
      "auto_config_kernel_parameter": true,
      "nfqueue_enable": true,
      "dial_mode": "domain++"
    }
  ],
  "experimental": {
    "runtime": {
      "data_dir": "/var/lib/honk",
      "udp_check_dns": ["dns.google:53", "8.8.8.8", "2001:4860:4860::8888"],
      "check_interval_secs": 30,
      "check_tolerance_ms": 50,
      "preconnect_node_count": 0
    }
  }
}
```

## `log` fields

| Key | Default | Meaning |
| --- | --- | --- |
| `disabled` | `false` | Disable logging completely (equivalent to `level: "off"`). |
| `level` | `"info"` | Startup log filter in `RUST_LOG` syntax. `RUST_LOG` env and `--debug` take precedence. |
| `output` | `""` | Append-only log file path. Relative paths resolve below `experimental.runtime.data_dir`. |
| `timestamp` | `true` | Include timestamps in log lines. |
| `syslog_addr` | `""` | TCP syslog destination (`ip:port`). Required when `syslog_dns_enabled` is `true`. |
| `syslog_dns_enabled` | `false` | Enable client DNS audit over RFC 5424 syslog (requires the `dns_syslog` feature; see [DNS audit](../design/dns-syslog.md)). |
| `syslog_cee_enabled` | `false` | Prefix the syslog JSON body with `@cee: `. |
| `syslog_hostname` | `""` | RFC 5424 sender hostname (empty reads system hostname once at startup). |
| `syslog_app_name` | `"honk"` | RFC 5424 APP-NAME (`1–48` printable ASCII bytes without spaces). |

## `inbounds[type="ebpf"]` fields

| Key | Default | Meaning |
| --- | --- | --- |
| `tag` | `"ebpf-in"` | Inbound listener tag. |
| `tproxy_port` | `12345` | TCP/UDP transparent-listener port in `daens`. Restart required. |
| `tproxy_mark` | `134217728` (`0x08000000`) | Fixed fwmark shared with the compiled eBPF datapath. |
| `routing_mark` | `0` (effective `0x100`) | Process-wide `SO_MARK` for honk-originated sockets and exact datapath bypass; see [Socket marks](#socket-marks). |
| `disable_waiting_network` | `false` | Compatibility flag; unresolved `auto` interfaces stay pending without blocking startup. |
| `lan_interface` | `[]` | LAN interfaces whose TC hooks intercept forwarded traffic; see [Interface semantics](#interface-semantics). |
| `wan_interface` | `[]` | WAN interfaces whose TC hooks intercept host-originated TCP/UDP; see [Interface semantics](#interface-semantics). |
| `auto_config_kernel_parameter` | `false` | Best-effort sysctl setup flag on Linux (ignored on Android). |
| `nfqueue_enable` | Linux: `true`; Android: `false` | Held-first-packet NFQUEUE 320 staging for ambiguous LAN-forwarded UDP. Requires real eBPF and a restart. |
| `dial_mode` | `"domain"` | Destination-domain discovery mode: `ip`, `domain`, `domain+`, or `domain++`; see [Dial modes](#dial-modes). |
| `vpn_server_bypass` | omitted (disabled) | External VPN server bypass object; see [`vpn_server_bypass`](#vpn_server_bypass). |

### `vpn_server_bypass`

Replaces the removed flat `vpn_server_ip`, `vpn_server_port`, `vpn_server_l4proto`, and `vpn_interface_address` fields:

```json
{
  "inbounds": [
    {
      "type": "ebpf",
      "tag": "ebpf-in",
      "wan_interface": ["wlan0"],
      "vpn_server_bypass": {
        "enabled": true,
        "network": ["udp"],
        "ip_cidr": ["203.0.113.0/24"],
        "port": [500, 4500],
        "port_range": [],
        "vpn_interface_address": ["10.8.0.0/16"]
      }
    }
  ]
}
```

When `enabled` is `true`, `wan_interface`, `ip_cidr` (no `/0`, max 4096 entries), and at least one `port` or `port_range` (excluding port `53`) are required. `network` accepts `"tcp"` and `"udp"` (empty means both). Changing any field requires a restart.

## `experimental.runtime` fields

Cross-platform runtime tuning lives under `experimental.runtime`; see the full field table in the [experimental reference](./experimental.md#runtime).

### `udp_check_dns`

`experimental.runtime.udp_check_dns` sets the explicit DNS targets for UDP health checks and routed UDP recovery (see [group exit liveness](./groups.md#exit-liveness)). Bare IPv4/IPv6, `[IPv6]`, and hostnames default to port `53`; explicit ports must be numeric in `1..=65535`. When omitted, ordinary node and CLI probes use `["dns.google:53", "8.8.8.8", "2001:4860:4860::8888"]`, while routed UDP recovery requires an explicit list.

## Data directory and asset paths

`experimental.runtime.data_dir` (default `"/var/lib/honk"` on Linux, `"/data/adb/honk"` on Android, `%LOCALAPPDATA%\honk` on Windows) is the process-wide root for generated state (`<data_dir>/state/honk.db`) and relative runtime-supplied assets. Relative writable artifacts and dependencies check `<data_dir>/<path>`, `/var/share/honk/<path>`, then the legacy config/working directory. Geo assets (`geosite.dat`, `geoip.dat`) search `$DAE_LOCATION_ASSET`, `<data_dir>`, `/var/share/honk`, the working directory, honk share directories, and dae share directories.

## Socket marks

`inbounds[type="ebpf"].routing_mark` set to `0` (or omitted) retains the historical effective mark `0x100`. A nonzero value replaces `0x100` instead of OR-ing with it. Validation rejects reserved bits `0xc8000000` (including the TPROXY bit `0x08000000`). The value is process-scoped; changing it requires a restart. Direct-rule marks override the global mark for that direct flow's policy-routing payload; see [routing marks](./routing.md#policy-routing-marks).

## Shutdown

Setting `experimental.runtime.shutdown_wait_connections: true` gives accepted connections up to five seconds to finish on an ordinary shutdown before remaining connections are closed and joined. It does not change reload retirement, teardown ordering ([runtime teardown](../design/control-plane.md#runtime-teardown)), or the native API's independent HTTP grace.

## Reloading health checks and TLS mode

honk captures `check_interval_secs`, the first `tcp_check_url`, `tcp_check_http_method` (while HTTP probing is enabled), and the effective `udp_check_dns` target for ordinary node probes at startup. A SIGHUP reload that changes any of those effective values is rejected and keeps the active configuration. `check_tolerance_ms` updates URLTest tolerances on reload.

## Interface semantics

- Empty `lan_interface` is literal: no LAN TC hooks are installed and `lo` is never substituted.
- `auto` resolves to the lowest-metric IPv4 default-route interface in the main table (or via IPv4 policy rules on Android). Unresolved `auto` entries stay pending without failing startup.
- Link-type framing selects `_l2` (Ethernet/bridge/bond/vlan/veth/etc.) or `_l3` (`ARPHRD_NONE`, PPP, RAWIP, IPIP, IP6TNL, SIT, point-to-point GRE). `lo`, `vcan`, InfiniBand, `dae0`/`dae0peer`, and VRF masters are refused; refusal never fails startup and is reported via the `interface_binding` [degradation](./api.md#native-api).
- `IfaceWatcher` reconciles link, address, route, and policy-rule changes (plus a 60-second fallback tick). See [Interface reconciliation](../design/datapath.md#interface-reconciliation).

## Dial modes

| Mode | Sniffing | Domain verification | Routing and dial behavior |
| --- | --- | --- | --- |
| `ip` | No | Not applicable | Keep original destination IP; do not sniff or re-run routing. |
| `domain` | Yes | Verified against destination IP | Re-run routing on verified name; proxy outbounds may dial by verified name. |
| `domain+` | Yes | No | Keep initial IP-rule decision; proxy outbounds use sniffed domain as target. |
| `domain++` | Yes | No | Re-evaluate non-reserved routing decisions from sniffed SNI/Host. |

## TUN congestion control

`inbounds[type="tun"].congestion` selects the controller for the connections honk terminates from the TUN device: `bbr` (default), `bbr3`, `cubic` or `reno`. Other values fail validation. `bbr3` loses far less than `bbr` where buffers are shallow, but gives up most of the bandwidth on a path that loses 2% or more for other reasons.

## Inbounds behind a TCP load balancer

Behind HAProxy, nginx `stream` or a cloud load balancer, honk sees the address of the balancer instead of the client's. `proxy_protocol_trusted` makes a `vless`, `vmess`, `trojan` or `anytls` inbound read the client address from a PROXY protocol header, version 1 or 2. Routing rules and logs then use that address.

```json
{ "type": "trojan", "tag": "trojan-in", "listen": "0.0.0.0:443", "proxy_protocol_trusted": ["10.0.0.5", "fd00::/8"] }
```

The example leaves out users and TLS. The value is one address or network, or a list of them. Once it is set, honk drops every TCP connection that comes from another address or does not send a valid header within 5 seconds, so clients can no longer connect directly. Turn the header on at the balancer at the same time. HTTP/3 connections of a VLESS XHTTP inbound carry no header and are not restricted.

## `certificate` fields

Which certificate authorities honk trusts for TLS and QUIC: proxy servers, encrypted DNS, downloads and Tailscale. Without this section honk uses the Mozilla list built into it; on Linux, downloads use the system's list. A `tls.certificate` on an outbound still replaces the list for that outbound.

| Field | Meaning |
| --- | --- |
| `store` | Where the list starts: `system` (default when the section is present), `mozilla` or `none`. sing-box's `chrome` is refused, because honk does not include that list. |
| `certificate` | More CA certificates, as PEM text. |
| `certificate_path` | PEM files with more CA certificates. A missing file or one without a certificate fails validation. |
| `certificate_directory_path` | Directories with such files. Other files in them and a missing directory are ignored. |

honk reads the files when it starts. Unlike sing-box it does not watch them, so restart honk after changing them or this section. ACME orders and `verify_client_url` of a DERP service always use the system's list.

## `ntp` fields

With `enabled: true` honk asks a time server and uses that time instead of a wrong system clock. It matters for VMess, Shadowsocks 2022, Snell v6 and REALITY, whose servers refuse a client with the wrong time, and for the dates of certificates.

| Field | Default | Meaning |
| --- | --- | --- |
| `enabled` | `false` | Ask the server. Without it the section does nothing. |
| `server`, `server_port` | `time.apple.com`, `123` | The time server. |
| `interval` | `30m` | Time between two questions. After a failed one, honk asks again after a minute. |
| `detour` | direct | Outbound or group to ask through. It has to carry UDP. |
| `domain_resolver` | `route.default_domain_resolver` | DNS server for the name of the time server. |
| `write_to_system` | `false` | Also set the system clock. Works on Linux and Android and needs the `CAP_SYS_TIME` capability; if it fails, honk warns and only uses the time itself. |

honk refuses other dial options of sing-box here. Tailscale's WireGuard handshakes, ACME orders and the times in logs keep using the system clock. A change needs a restart.

## `network_namespaces` fields

On Linux and Android, honk can listen and connect in other network namespaces than its own.

```json
{
  "network_namespaces": [
    { "tag": "lab", "path": "lab" },
    { "type": "unshare", "tag": "own", "pid_file": "own.pid" }
  ],
  "inbounds": [
    { "type": "mixed", "tag": "in", "listen": "127.0.0.1", "listen_port": 1080, "netns": "own" }
  ],
  "outbounds": [
    { "type": "socks", "tag": "out", "server": "10.0.0.2", "server_port": 1080, "netns": "lab" }
  ]
}
```

| Field | Default | Meaning |
| --- | --- | --- |
| `tag` | required | Name for the `netns` options. |
| `type` | `default` | `default` uses a namespace that exists. `unshare` makes a new one, with only the loopback interface, that lives as long as honk. |
| `path` | required for `default` | Path of the namespace, or its name below `/run/netns` (`ip netns add <name>`). It has to exist when honk starts. |
| `pid_file` | none | Only for `unshare`: file for the ID of the thread that holds the namespace. `nsenter -n -t <id>` enters it. A relative path is below the data directory. |

`netns` takes a tag, a path or a name below `/run/netns`. Proxy outbounds and all inbounds except `tun` and `ebpf` have it. For an outbound it places the connections to its server; names are still looked up in honk's own namespace. The group health check that only opens a TCP connection skips these nodes; the URL test covers them. `direct` outbounds take no options, `netns` included.

honk needs the `CAP_SYS_ADMIN` capability to use another namespace. Other systems refuse to start with this section. A change of the section needs a restart.

## sing-box options honk refuses

honk reads these sing-box options but does not implement them. A value other than the sing-box default fails validation, so a copied configuration cannot lose a setting silently. Remove the key.

`endpoint_independent_nat` of a `tun` inbound, which sing-box itself removed, only gives a warning, because removing it changes nothing.

| Where | Options |
| --- | --- |
| Proxy `outbounds[]` | `reuse_addr`, `disable_tcp_keep_alive`, `tcp_keep_alive`, `tcp_keep_alive_interval`, `network_strategy`, `network_type`, `fallback_network_type`, `fallback_delay` |
| `mixed`, `socks`, `http`, `redirect`, `tproxy` and `direct` inbounds; other server inbounds refuse the keys at any value | `bind_interface`, `routing_mark`, `reuse_addr`, `udp_timeout`, `detour`, `proxy_protocol`, `proxy_protocol_accept_no_header` |
| `tun` inbound | `netns`, `exclude_mptcp`, `loopback_address`, `udp_mapping`, `udp_filtering`, `udp_nat_max` |
| `route` | `find_neighbor`, `dhcp_lease_files` |

## Related docs

- [Configuration guide](../configuration.md)
- [Experimental reference](./experimental.md)
- [DNS reference](./dns.md)
- [Routing reference](./routing.md)
- [NFQUEUE design](../design/nfqueue.md)
