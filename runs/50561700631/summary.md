# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.16 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 91.7 | 54.07 | 54.41 | 131.745 | 0.2 | 187356.9 / 3.01 | 27817.6 | 58912.0 / 0.802 | 0.2 | 86921.2 (0.876) | 39.95 |
| `honk_tun_direct` | 36.3 | 35.52 | 95.8 | 37.372 | 212.6 | 122585.6 / 2.69 | 31271.8 | 59766.5 / 0.893 | 64.2 | 67683.2 (0.96) | 61.49 |
| `honk_tproxy_direct` | 38.5 | 32.0 | 59.24 | 63.695 | 162.6 | 141884.9 / 2.1 | 21132.4 | 54924.4 / 0.832 | 44.9 | 72502.0 (0.624) | 59.1 |
| `singbox_ebpf_socket_assign_direct` | 149.5 | 65.16 | 113.94 | 62.346 | 80.9 | 119310.8 / 2.97 | 8033.6 | 69869.7 / 1.005 | 148.1 | 36573.6 (1.072) | 104.02 |
| `singbox_tun_go_direct` | 192.2 | 61.36 | 84.66 | 60.652 | 81.1 | 112341.9 / 3.04 | 5939.7 | 70384.3 / 1.164 | 50.0 | 35625.8 (0.883) | 84.66 |
| `singbox_tun_go_pure_direct` | 51.6 | 61.0 | 234.59 | 19.094 | 101.3 | 75629.6 / 2.49 | 8484.7 | 65661.8 / 1.036 | 44.1 | 67867.9 (0.8) | 89.52 |
| `concord_tproxy_direct` | 22.8 | 17.57 | 19.01 | 62.685 | 77.7 | 123786.1 / 2.47 | 11866.9 | 57896.1 / 0.893 | 52.3 | 71522.9 (0.597) | 18.85 |
| `concord_tun_system_direct` | 24.5 | 18.88 | 47.89 | 52.65 | 158.2 | 121584.5 / 3.5 | 20027.3 | 58302.3 / 0.866 | 58.4 | 69007.8 (0.679) | 26.63 |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 131.75G / 187.4k / 54.4M | 62.35G / 119.3k / 113.9M | 60.65G / 112.3k / 84.7M | 62.69G / 123.8k / 19.0M | 52.65G / 121.6k / 47.9M |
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
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +111.3% (honk better) | +57.0% (honk better) | -52.2% (honk better) |
| Direct (honk eBPF vs honk TUN) | +252.5% (honk better) | +52.8% (honk better) | -43.2% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +1.6% (honk better) | +14.6% (honk better) | +211.6% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -38.4% (sing-box better) | +9.1% (honk better) | +13.2% (sing-box better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +95.7% (honk better) | +62.1% (honk better) | -59.2% (honk better) |
| Direct (honk TUN vs concord TUN system) | -29.0% (concord better) | +0.8% (honk better) | +100.0% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +117.2% (honk better) | +66.8% (honk better) | -35.7% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +110.2% (honk better) | +51.4% (honk better) | +186.2% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +150.2% (honk better) | +54.1% (honk better) | +13.6% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Gbps" 0 --> 165
  bar [131.745, 37.372, 63.695, 62.346, 60.652, 19.094, 62.685, 52.65]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "MiB" 0 --> 293
  bar [54.41, 95.8, 59.24, 113.94, 84.66, 234.59, 19.01, 47.89]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Req/sec" 0 --> 224828
  bar [187356.9, 122585.6, 141884.9, 119310.8, 112341.9, 75629.6, 123786.1, 121584.5]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15787 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 80 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2981, `ns_proxy.Tcp.RetransSegs` 12 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4825, `ns_proxy.Tcp.RetransSegs` 23 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1059 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 827, `ns_proxy.Tcp.RetransSegs` 7127 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 865, `ns_proxy.Tcp.RetransSegs` 25377 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 90 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2508 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 10 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 32393, `ns_proxy.Tcp.RetransSegs` 23499 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 360 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_proxy.Tcp.RetransSegs` 1 |
