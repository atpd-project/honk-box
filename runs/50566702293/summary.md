# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.18 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 81.0 | 43.68 | 43.81 | 132.364 | 0.1 | 190963.5 / 2.92 | 26822.0 | 58729.8 / 0.799 | 0.1 | 84046.3 (0.78) | 35.41 |
| `honk_tun_direct` | 36.2 | 35.47 | 100.34 | 39.406 | 208.6 | 123275.9 / 2.65 | 31704.9 | 58935.8 / 0.891 | 63.6 | 67620.8 (0.947) | 60.59 |
| `honk_tun_redirect_direct` | 63.3 | 35.78 | 44.69 | 64.1 | 164.7 | 135477.1 / 2.24 | 20485.0 | 59047.5 / 0.89 | 63.0 | 64820.6 (0.972) | 43.6 |
| `honk_tproxy_direct` | 37.1 | 32.74 | 59.25 | 65.96 | 162.9 | 142042.0 / 2.13 | 22032.0 | 53818.8 / 0.842 | 44.9 | 71289.8 (0.716) | 59.15 |
| `singbox_ebpf_socket_assign_direct` | 146.7 | 65.32 | 114.71 | 65.056 | 80.5 | 122234.8 / 2.95 | 8007.9 | 71762.2 / 0.967 | 144.8 | 37576.0 (1.083) | 107.68 |
| `singbox_tun_go_direct` | 172.9 | 62.16 | 90.36 | 64.828 | 80.8 | 115053.7 / 3.06 | 6564.0 | 71399.8 / 1.125 | 49.3 | 36665.2 (0.772) | 90.36 |
| `singbox_tun_go_pure_direct` | 51.0 | 61.11 | 234.86 | 19.803 | 101.3 | 76520.9 / 2.47 | 8896.5 | 66363.2 / 1.018 | 43.4 | 68998.7 (0.788) | 89.19 |
| `concord_tproxy_direct` | 22.6 | 17.64 | 27.49 | 64.984 | 78.7 | 125706.8 / 2.42 | 11612.3 | 57760.0 / 0.874 | 51.6 | 68716.9 (0.589) | 19.59 |
| `concord_tun_system_direct` | 23.3 | 18.9 | 47.95 | 54.505 | 157.6 | 122778.4 / 3.46 | 20588.1 | 58385.5 / 0.866 | 57.0 | 69575.9 (0.647) | 24.72 |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 132.36G / 191.0k / 43.8M | 65.06G / 122.2k / 114.7M | 64.83G / 115.1k / 90.4M | 64.98G / 125.7k / 27.5M | 54.51G / 122.8k / 48.0M |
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
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +103.5% (honk better) | +56.2% (honk better) | -61.8% (honk better) |
| Direct (honk eBPF vs honk TUN) | +235.9% (honk better) | +54.9% (honk better) | -56.3% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +1.5% (honk better) | +13.0% (honk better) | +115.5% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -39.2% (sing-box better) | +7.1% (honk better) | +11.0% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | -1.1% (sing-box better) | +17.8% (honk better) | -50.5% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +99.0% (honk better) | +61.1% (honk better) | -57.3% (honk better) |
| Direct (honk TUN vs concord TUN system) | -27.7% (concord better) | +0.4% (honk better) | +109.3% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +104.2% (honk better) | +66.0% (honk better) | -51.5% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +103.7% (honk better) | +51.9% (honk better) | +59.4% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +142.8% (honk better) | +55.5% (honk better) | -8.6% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Gbps" 0 --> 166
  bar [132.364, 39.406, 64.1, 65.96, 65.056, 64.828, 19.803, 64.984, 54.505]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "MiB" 0 --> 293
  bar [43.81, 100.34, 44.69, 59.25, 114.71, 90.36, 234.86, 27.49, 47.95]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Req/sec" 0 --> 229156
  bar [190963.5, 123275.9, 135477.1, 142042.0, 122234.8, 115053.7, 76520.9, 125706.8, 122778.4]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7069 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3962 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3636, `ns_proxy.Tcp.RetransSegs` 10 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4173, `ns_proxy.Tcp.RetransSegs` 323 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3725, `ns_proxy.Tcp.RetransSegs` 17 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6591 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 691, `ns_proxy.Tcp.RetransSegs` 9907 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 138 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 797, `ns_proxy.Tcp.RetransSegs` 38469 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 367 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1869 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 390 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 30105, `ns_proxy.Tcp.RetransSegs` 17553 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 395 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 182, `ns_proxy.Tcp.RetransSegs` 3 |
