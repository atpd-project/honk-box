# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `47.75 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `30s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_vless_tls` | 86.6 | 48.41 | 61.8 | 29.914 | 136.5 | 88720.7 / 3.19 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 146.9 | 66.51 | 111.3 | 18.009 | 121.8 | 77687.2 / 3.88 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 193.8 | 63.11 | 108.0 | 17.158 | 123.2 | 73200.8 / 4.1 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.4 | 20.93 | 26.36 | 18.232 | 181.5 | 86413.3 / 3.12 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.3 | 22.14 | 59.8 | 13.719 | 194.6 | 82774.7 / 3.11 | - | - | - | - | - |
| `honk_trojan` | 91.5 | 47.98 | 61.37 | 30.205 | 137.6 | 86955.1 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 134.4 | 66.57 | 110.91 | 18.602 | 123.9 | 77948.5 / 3.88 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 132.6 | 63.26 | 106.43 | 18.323 | 124.5 | 74133.1 / 4.08 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.6 | 20.84 | 26.34 | 18.36 | 181.1 | 86681.8 / 3.14 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.7 | 22.08 | 59.47 | 13.948 | 195.3 | 82786.9 / 3.11 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | - | - | - | - | - |
| **VLESS+TLS** | 29.91G / 88.7k / 61.8M | 18.01G / 77.7k / 111.3M | 17.16G / 73.2k / 108.0M | 18.23G / 86.4k / 26.4M | 13.72G / 82.8k / 59.8M |
| **VLESS+Vision** | - | - | - | - | - |
| **SS AEAD** | - | - | - | - | - |
| **SS-2022** | - | - | - | - | - |
| **Snell v6** | - | - | - | - | - |
| **Hysteria2** | - | - | - | - | - |
| **Trojan+TLS** | 30.20G / 87.0k / 61.4M | 18.60G / 77.9k / 110.9M | 18.32G / 74.1k / 106.4M | 18.36G / 86.7k / 26.3M | 13.95G / 82.8k / 59.5M |
| **VMess** | - | - | - | - | - |
| **AnyTLS** | - | - | - | - | - |
| **TUIC** | - | - | - | - | - |
| **Naive** | - | - | - | - | - |
| **TrustTunnel H2** | - | - | - | - | - |
| **TrustTunnel H3** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +66.1% (honk better) | +14.2% (honk better) | -44.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +74.3% (honk better) | +21.2% (honk better) | -42.8% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +64.1% (honk better) | +2.7% (honk better) | +134.4% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +118.0% (honk better) | +7.2% (honk better) | +3.3% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan"]
  y-axis "Gbps" 0 --> 38
  bar [29.914, 18.009, 17.158, 18.232, 13.719, 30.205, 18.602, 18.323, 18.36, 13.948]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan"]
  y-axis "MiB" 0 --> 139
  bar [61.8, 111.3, 108.0, 26.36, 59.8, 61.37, 110.91, 106.43, 26.34, 59.47]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan"]
  y-axis "Req/sec" 0 --> 106464
  bar [88720.7, 77687.2, 73200.8, 86413.3, 82774.7, 86955.1, 77948.5, 74133.1, 86681.8, 82786.9]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_vless_tls` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12437, `ns_proxy.Tcp.RetransSegs` 1827, `ns_upstream.Tcp.RetransSegs` 63 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 945 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14297, `ns_proxy.Tcp.RetransSegs` 2265, `ns_upstream.Tcp.RetransSegs` 10044, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 680 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5655, `ns_proxy.Tcp.RetransSegs` 2211, `ns_upstream.Tcp.RetransSegs` 10804, `ns_upstream.TcpExt.PruneCalled` 33 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9453, `ns_proxy.Tcp.RetransSegs` 350, `ns_upstream.Tcp.RetransSegs` 69 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4784, `ns_proxy.Tcp.RetransSegs` 159, `ns_upstream.Tcp.RetransSegs` 52 |
| `honk_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12667, `ns_proxy.Tcp.RetransSegs` 3200, `ns_upstream.Tcp.RetransSegs` 50 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 1134 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12801, `ns_proxy.Tcp.RetransSegs` 4206, `ns_upstream.Tcp.RetransSegs` 15556, `ns_upstream.TcpExt.PruneCalled` 7 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 896 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5898, `ns_proxy.Tcp.RetransSegs` 3211, `ns_upstream.Tcp.RetransSegs` 15540, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8418, `ns_proxy.Tcp.RetransSegs` 388, `ns_upstream.Tcp.RetransSegs` 50 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 925 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4064, `ns_proxy.Tcp.RetransSegs` 131, `ns_upstream.Tcp.RetransSegs` 85 |
