# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.16 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 86.7 | 43.27 | 43.4 | 131.813 | 0.1 | 189624.2 / 2.72 | 30994.6 | 57528.3 / 0.804 | 0.1 | 86219.4 (0.789) | 35.72 |
| `honk_tun_direct` | 36.0 | 35.8 | 97.23 | 40.223 | 212.4 | 122433.8 / 2.67 | 31499.2 | 56326.3 / 0.934 | 62.8 | 66275.5 (0.971) | 61.98 |
| `singbox_ebpf_socket_assign_direct` | 145.8 | 64.99 | 113.82 | 67.047 | 80.4 | 122342.8 / 2.81 | 7955.5 | 71534.2 / 0.979 | 145.8 | 36656.2 (1.081) | 108.99 |
| `singbox_tun_go_direct` | 201.6 | 62.12 | 85.21 | 64.39 | 85.5 | 113604.0 / 2.99 | 6017.5 | 68278.1 / 1.231 | 48.6 | 36061.9 (0.788) | 85.21 |
| `concord_tproxy_direct` | 24.9 | 17.56 | 27.45 | 56.98 | 65.0 | 123382.4 / 2.44 | 11473.2 | 54880.2 / 0.898 | 50.3 | 70477.9 (0.592) | 19.55 |
| `concord_tun_system_direct` | 23.8 | 19.05 | 48.19 | 53.443 | 157.8 | 122434.5 / 3.43 | 20905.9 | 54834.3 / 0.884 | 55.3 | 68519.8 (0.666) | 24.87 |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 131.81G / 189.6k / 43.4M | 67.05G / 122.3k / 113.8M | 64.39G / 113.6k / 85.2M | 56.98G / 123.4k / 27.4M | 53.44G / 122.4k / 48.2M |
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
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +96.6% (honk better) | +55.0% (honk better) | -61.9% (honk better) |
| Direct (honk eBPF vs honk TUN) | +227.7% (honk better) | +54.9% (honk better) | -55.4% (honk better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -37.5% (sing-box better) | +7.8% (honk better) | +14.1% (sing-box better) |
| Direct (honk TUN vs concord TUN system) | -24.7% (concord better) | -0.0% (concord better) | +101.8% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +104.7% (honk better) | +66.9% (honk better) | -49.1% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +131.3% (honk better) | +53.7% (honk better) | +58.1% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +146.6% (honk better) | +54.9% (honk better) | -9.9% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct"]
  y-axis "Gbps" 0 --> 165
  bar [131.813, 40.223, 67.047, 64.39, 56.98, 53.443]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct"]
  y-axis "MiB" 0 --> 142
  bar [43.4, 97.23, 113.82, 85.21, 27.45, 48.19]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct"]
  y-axis "Req/sec" 0 --> 227549
  bar [189624.2, 122433.8, 122342.8, 113604.0, 123382.4, 122434.5]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11818 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 993 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3426, `ns_proxy.Tcp.RetransSegs` 9 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 712, `ns_proxy.Tcp.RetransSegs` 5314 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 50751, `ns_proxy.Tcp.RetransSegs` 36640, `ns_upstream.TcpExt.PruneCalled` 5 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 4956, `ns_proxy.Tcp.RetransSegs` 1 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 22369, `ns_proxy.Tcp.RetransSegs` 29231, `ns_upstream.TcpExt.PruneCalled` 1, `ns_upstream.TcpExt.RcvPruned` 1, `ns_upstream.TcpExt.TCPRcvQDrop` 1 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 440 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 306, `ns_proxy.Tcp.RetransSegs` 7 |
