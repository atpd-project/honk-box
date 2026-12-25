# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.12 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `30s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 86.9 | 43.79 | 60.64 | 134.895 | 0.1 | 187026.1 / 2.91 | 29978.3 | 377022.8 / 0.118 | 0.1 | 91982.0 (0.84) | 44.79 |
| `honk_tun_direct` | 37.1 | 43.5 | 97.26 | 56.615 | 158.7 | 128818.0 / 3.29 | 29038.5 | 147158.7 / 0.318 | 109.6 | 69997.9 (0.997) | 72.39 |
| `honk_tun_redirect_direct` | 64.4 | 43.29 | 48.29 | 66.517 | 78.4 | 126888.8 / 2.38 | 10296.4 | 140713.7 / 0.374 | 108.7 | 81505.7 (0.499) | 48.21 |
| `honk_tproxy_direct` | 24.4 | 39.39 | 50.75 | 66.255 | 74.0 | 133025.3 / 2.27 | 10455.4 | 142284.1 / 0.315 | 91.7 | 75180.6 (0.585) | 50.37 |
| `singbox_ebpf_socket_assign_direct` | 148.3 | 64.46 | 115.83 | 68.933 | 83.3 | 121775.5 / 2.85 | 4717.1 | 79461.7 / 0.879 | 162.8 | 36565.6 (1.086) | 105.96 |
| `singbox_tun_go_direct` | 178.9 | 61.31 | 86.16 | 64.4 | 81.6 | 112985.1 / 3.02 | 3857.6 | 93727.5 / 0.83 | 58.3 | 36127.1 (0.811) | 86.16 |
| `singbox_tun_go_pure_direct` | 50.4 | 60.7 | 234.12 | 20.292 | 101.4 | 80817.2 / 2.39 | 5136.7 | 108138.4 / 0.856 | 57.6 | 67336.9 (0.832) | 88.31 |
| `concord_tproxy_direct` | 23.1 | 17.48 | 27.74 | 61.125 | 76.0 | 122516.6 / 2.46 | 6283.3 | 137044.5 / 0.313 | 110.6 | 70651.5 (0.605) | 19.88 |
| `concord_tun_system_direct` | 24.0 | 18.64 | 47.74 | 54.617 | 159.8 | 123263.5 / 3.23 | 20120.9 | 134960.4 / 0.378 | 108.3 | 67672.5 (0.691) | 24.57 |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 134.90G / 187.0k / 60.6M | 68.93G / 121.8k / 115.8M | 64.40G / 113.0k / 86.2M | 61.12G / 122.5k / 27.7M | 54.62G / 123.3k / 47.7M |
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
| **Naive** | - | - | - | - | - |
| **TrustTunnel H2** | - | - | - | - | - |
| **TrustTunnel H3** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +95.7% (honk better) | +53.6% (honk better) | -47.6% (honk better) |
| Direct (honk eBPF vs honk TUN) | +138.3% (honk better) | +45.2% (honk better) | -37.7% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +8.4% (honk better) | +8.6% (honk better) | +82.9% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -12.1% (sing-box better) | +14.0% (honk better) | +12.9% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +3.3% (honk better) | +12.3% (honk better) | -44.0% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +179.0% (honk better) | +59.4% (honk better) | -58.5% (honk better) |
| Direct (honk TUN vs concord TUN system) | +3.7% (honk better) | +4.5% (honk better) | +103.7% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +109.5% (honk better) | +65.5% (honk better) | -29.6% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +120.7% (honk better) | +52.7% (honk better) | +118.6% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +147.0% (honk better) | +51.7% (honk better) | +27.0% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Gbps" 0 --> 169
  bar [134.895, 56.615, 66.517, 66.255, 68.933, 64.4, 20.292, 61.125, 54.617]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "MiB" 0 --> 292
  bar [60.64, 97.26, 48.29, 50.75, 115.83, 86.16, 234.12, 27.74, 47.74]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Req/sec" 0 --> 224431
  bar [187026.1, 128818.0, 126888.8, 133025.3, 121775.5, 112985.1, 80817.2, 122516.6, 123263.5]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 36275 |
| `honk_tun_direct` | `tcp_8stream` | `ns_proxy.Tcp.RetransSegs` 3 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 39 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2864, `ns_proxy.Tcp.RetransSegs` 65610 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 49, `ns_proxy.Tcp.RetransSegs` 321 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1817, `ns_proxy.Tcp.RetransSegs` 79070, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 142, `ns_proxy.Tcp.RetransSegs` 26 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1678, `ns_proxy.Tcp.RetransSegs` 4952 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3066 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2254, `ns_proxy.Tcp.RetransSegs` 74516, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 135 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3625 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 833 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2079, `ns_proxy.Tcp.RetransSegs` 72693, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 810, `ns_proxy.Tcp.RetransSegs` 3 |
