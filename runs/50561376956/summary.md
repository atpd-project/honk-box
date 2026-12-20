# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.16 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 116.4 | 39.84 | 45.26 | 134.323 | 0.1 | 189726.5 / 2.89 | 25150.0 | 58294.5 / 0.8 | 0.1 | 84409.8 (0.808) | 38.3 |
| `honk_tun_direct` | 36.4 | 35.25 | 109.38 | 39.474 | 214.1 | 123372.1 / 2.67 | 31729.8 | 57594.2 / 0.898 | 63.8 | 68261.2 (0.919) | 61.52 |
| `singbox_ebpf_socket_assign_direct` | 145.2 | 65.67 | 115.5 | 63.7 | 80.6 | 120964.1 / 2.94 | 7611.6 | 70930.5 / 0.999 | 148.1 | 36891.2 (1.109) | 105.12 |
| `singbox_tun_go_direct` | 206.4 | 61.82 | 84.99 | 62.598 | 83.6 | 113617.1 / 2.99 | 6125.8 | 70898.5 / 1.233 | 50.1 | 35457.9 (0.834) | 84.99 |
| `singbox_tun_go_pure_direct` | 50.4 | 61.22 | 233.59 | 19.277 | 101.3 | 75860.6 / 2.5 | 8681.2 | 65955.8 / 1.032 | 43.9 | 67457.2 (0.786) | 88.21 |
| `concord_tproxy_direct` | 24.2 | 17.6 | 26.98 | 63.61 | 78.3 | 125286.4 / 2.43 | 11931.5 | 57465.6 / 0.872 | 51.8 | 70013.0 (0.588) | 19.08 |
| `concord_tun_system_direct` | 23.1 | 18.91 | 48.0 | 53.606 | 157.1 | 123181.1 / 3.43 | 20916.1 | 57673.1 / 0.874 | 56.6 | 68073.6 (0.675) | 24.79 |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 134.32G / 189.7k / 45.3M | 63.70G / 121.0k / 115.5M | 62.60G / 113.6k / 85.0M | 63.61G / 125.3k / 27.0M | 53.61G / 123.2k / 48.0M |
| **VLESS+TLS** | - | - | - | - | - |
| **VLESS+Vision** | - | - | - | - | - |
| **SS AEAD** | - | - | - | - | - |
| **SS-2022** | - | - | - | - | - |
| **Snell v6** | - | - | - | - | - |
| **Hysteria2** | - | - | - | - | - |
| **Trojan+TLS** | - | - | - | - | - |
| **VMess** | - | - | - | - | - |
| **AnyTLS** | - | - | - | - | - |
| **TUIC** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +110.9% (honk better) | +56.8% (honk better) | -60.8% (honk better) |
| Direct (honk eBPF vs honk TUN) | +240.3% (honk better) | +53.8% (honk better) | -58.6% (honk better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -36.9% (sing-box better) | +8.6% (honk better) | +28.7% (sing-box better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +104.8% (honk better) | +62.6% (honk better) | -53.2% (honk better) |
| Direct (honk TUN vs concord TUN system) | -26.4% (concord better) | +0.2% (honk better) | +127.9% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +114.6% (honk better) | +67.0% (honk better) | -46.7% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +111.2% (honk better) | +51.4% (honk better) | +67.8% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +150.6% (honk better) | +54.0% (honk better) | -5.7% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Gbps" 0 --> 168
  bar [134.323, 39.474, 63.7, 62.598, 19.277, 63.61, 53.606]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "MiB" 0 --> 291
  bar [45.26, 109.38, 115.5, 84.99, 233.59, 26.98, 48.0]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Req/sec" 0 --> 227671
  bar [189726.5, 123372.1, 120964.1, 113617.1, 75860.6, 125286.4, 123181.1]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 63 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2104, `ns_proxy.Tcp.RetransSegs` 4 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2711, `ns_proxy.Tcp.RetransSegs` 10 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 778, `ns_proxy.Tcp.RetransSegs` 3582 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1282, `ns_proxy.Tcp.RetransSegs` 19813, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 495 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1868 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 235, `ns_proxy.Tcp.RetransSegs` 122 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1050, `ns_proxy.Tcp.RetransSegs` 19655, `ns_upstream.TcpExt.PruneCalled` 12 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 739 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6, `ns_proxy.Tcp.RetransSegs` 954 |
