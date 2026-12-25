# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.12 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `30s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_vless_tls` | 90.3 | 49.31 | 65.47 | 25.38 | 136.0 | 87558.5 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 138.2 | 66.19 | 117.66 | 17.234 | 123.4 | 77427.3 / 3.93 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 183.7 | 62.73 | 105.89 | 16.923 | 125.2 | 73898.3 / 4.09 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.9 | 20.81 | 26.79 | 17.232 | 178.4 | 86256.1 / 3.15 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.0 | 22.28 | 59.55 | 13.238 | 192.3 | 82904.6 / 3.12 | - | - | - | - | - |
| `honk_trojan` | 98.4 | 49.3 | 61.37 | 29.317 | 137.4 | 87473.7 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 137.7 | 67.27 | 114.56 | 17.508 | 123.5 | 77368.9 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 122.2 | 62.82 | 107.65 | 16.865 | 124.0 | 73714.1 / 4.08 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.8 | 20.91 | 26.94 | 17.191 | 178.6 | 86217.5 / 3.19 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.3 | 22.15 | 59.75 | 12.333 | 192.2 | 82241.4 / 3.14 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | - | - | - | - | - |
| **VLESS+TLS** | 25.38G / 87.6k / 65.5M | 17.23G / 77.4k / 117.7M | 16.92G / 73.9k / 105.9M | 17.23G / 86.3k / 26.8M | 13.24G / 82.9k / 59.5M |
| **VLESS+Vision** | - | - | - | - | - |
| **SS AEAD** | - | - | - | - | - |
| **SS-2022** | - | - | - | - | - |
| **Snell v6** | - | - | - | - | - |
| **Hysteria2** | - | - | - | - | - |
| **Trojan+TLS** | 29.32G / 87.5k / 61.4M | 17.51G / 77.4k / 114.6M | 16.86G / 73.7k / 107.7M | 17.19G / 86.2k / 26.9M | 12.33G / 82.2k / 59.8M |
| **VMess** | - | - | - | - | - |
| **AnyTLS** | - | - | - | - | - |
| **TUIC** | - | - | - | - | - |
| **Naive** | - | - | - | - | - |
| **TrustTunnel H2** | - | - | - | - | - |
| **TrustTunnel H3** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +47.3% (honk better) | +13.1% (honk better) | -44.4% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +50.0% (honk better) | +18.5% (honk better) | -38.2% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +47.3% (honk better) | +1.5% (honk better) | +144.4% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +91.7% (honk better) | +5.6% (honk better) | +9.9% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan"]
  y-axis "Gbps" 0 --> 37
  bar [25.38, 17.234, 16.923, 17.232, 13.238, 29.317, 17.508, 16.865, 17.191, 12.333]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan"]
  y-axis "MiB" 0 --> 147
  bar [65.47, 117.66, 105.89, 26.79, 59.55, 61.37, 114.56, 107.65, 26.94, 59.75]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan"]
  y-axis "Req/sec" 0 --> 105070
  bar [87558.5, 77427.3, 73898.3, 86256.1, 82904.6, 87473.7, 77368.9, 73714.1, 86217.5, 82241.4]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11165, `ns_proxy.Tcp.RetransSegs` 2152, `ns_upstream.Tcp.RetransSegs` 46 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 849 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13320, `ns_proxy.Tcp.RetransSegs` 2372, `ns_upstream.Tcp.RetransSegs` 12295, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 875 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5843, `ns_proxy.Tcp.RetransSegs` 6014, `ns_upstream.Tcp.RetransSegs` 12442 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9050, `ns_proxy.Tcp.RetransSegs` 346, `ns_upstream.Tcp.RetransSegs` 45 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2969, `ns_proxy.Tcp.RetransSegs` 119, `ns_upstream.Tcp.RetransSegs` 74 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11471, `ns_proxy.Tcp.RetransSegs` 1893, `ns_upstream.Tcp.RetransSegs` 42 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 797 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14403, `ns_proxy.Tcp.RetransSegs` 2257, `ns_upstream.Tcp.RetransSegs` 13337, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 863 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6590, `ns_proxy.Tcp.RetransSegs` 2843, `ns_upstream.Tcp.RetransSegs` 8904, `ns_upstream.TcpExt.PruneCalled` 7 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8839, `ns_proxy.Tcp.RetransSegs` 361, `ns_upstream.Tcp.RetransSegs` 10 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3769, `ns_proxy.Tcp.RetransSegs` 158, `ns_upstream.Tcp.RetransSegs` 52 |
