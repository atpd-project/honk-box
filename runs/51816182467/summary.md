# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.13 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `30s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_vless_tls` | 92.1 | 48.66 | 61.55 | 29.475 | 136.5 | 90030.0 / 3.19 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 148.0 | 66.31 | 113.52 | 18.769 | 123.4 | 80264.7 / 3.81 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 190.0 | 63.63 | 107.0 | 18.386 | 123.8 | 75634.4 / 3.95 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 25.5 | 20.81 | 26.92 | 18.255 | 180.9 | 87533.4 / 3.13 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 23.8 | 22.59 | 61.96 | 13.352 | 195.3 | 84095.2 / 3.07 | - | - | - | - | - |
| `honk_trojan` | 91.6 | 48.07 | 59.48 | 31.766 | 137.7 | 89745.6 / 3.18 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 133.2 | 67.2 | 117.22 | 19.049 | 124.2 | 79249.6 / 3.84 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 134.7 | 63.08 | 107.79 | 17.575 | 124.2 | 74766.9 / 4.05 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.7 | 20.84 | 26.63 | 17.537 | 180.1 | 87381.1 / 3.13 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.4 | 22.15 | 62.33 | 13.309 | 195.6 | 83457.3 / 3.1 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | - | - | - | - | - |
| **VLESS+TLS** | 29.48G / 90.0k / 61.5M | 18.77G / 80.3k / 113.5M | 18.39G / 75.6k / 107.0M | 18.25G / 87.5k / 26.9M | 13.35G / 84.1k / 62.0M |
| **VLESS+Vision** | - | - | - | - | - |
| **SS AEAD** | - | - | - | - | - |
| **SS-2022** | - | - | - | - | - |
| **Snell v6** | - | - | - | - | - |
| **Hysteria2** | - | - | - | - | - |
| **Trojan+TLS** | 31.77G / 89.7k / 59.5M | 19.05G / 79.2k / 117.2M | 17.57G / 74.8k / 107.8M | 17.54G / 87.4k / 26.6M | 13.31G / 83.5k / 62.3M |
| **VMess** | - | - | - | - | - |
| **AnyTLS** | - | - | - | - | - |
| **TUIC** | - | - | - | - | - |
| **Naive** | - | - | - | - | - |
| **TrustTunnel H2** | - | - | - | - | - |
| **TrustTunnel H3** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +57.0% (honk better) | +12.2% (honk better) | -45.8% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +60.3% (honk better) | +19.0% (honk better) | -42.5% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +61.5% (honk better) | +2.9% (honk better) | +128.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +120.8% (honk better) | +7.1% (honk better) | -0.7% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan"]
  y-axis "Gbps" 0 --> 40
  bar [29.475, 18.769, 18.386, 18.255, 13.352, 31.766, 19.049, 17.575, 17.537, 13.309]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan"]
  y-axis "MiB" 0 --> 146
  bar [61.55, 113.52, 107.0, 26.92, 61.96, 59.48, 117.22, 107.79, 26.63, 62.33]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan"]
  y-axis "Req/sec" 0 --> 108036
  bar [90030.0, 80264.7, 75634.4, 87533.4, 84095.2, 89745.6, 79249.6, 74766.9, 87381.1, 83457.3]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12358, `ns_proxy.Tcp.RetransSegs` 1996, `ns_upstream.Tcp.RetransSegs` 58 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 5, `ns_proxy.Tcp.RetransSegs` 10, `ns_upstream.Tcp.RetransSegs` 718 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11977, `ns_proxy.Tcp.RetransSegs` 2588, `ns_upstream.Tcp.RetransSegs` 10643, `ns_upstream.TcpExt.PruneCalled` 30 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1160 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6080, `ns_proxy.Tcp.RetransSegs` 2340, `ns_upstream.Tcp.RetransSegs` 12243, `ns_upstream.TcpExt.PruneCalled` 8 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8156, `ns_proxy.Tcp.RetransSegs` 391, `ns_upstream.Tcp.RetransSegs` 42 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4303, `ns_proxy.Tcp.RetransSegs` 147, `ns_upstream.Tcp.RetransSegs` 84 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12785, `ns_proxy.Tcp.RetransSegs` 1547, `ns_upstream.Tcp.RetransSegs` 49 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3, `ns_upstream.Tcp.RetransSegs` 966 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12549, `ns_proxy.Tcp.RetransSegs` 3084, `ns_upstream.Tcp.RetransSegs` 16457 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 918 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6483, `ns_proxy.Tcp.RetransSegs` 2388, `ns_upstream.Tcp.RetransSegs` 12564 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 10 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7418, `ns_proxy.Tcp.RetransSegs` 381, `ns_upstream.Tcp.RetransSegs` 54 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2814, `ns_proxy.Tcp.RetransSegs` 160, `ns_upstream.Tcp.RetransSegs` 66 |
