# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.12 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `30s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 101.1 | 45.08 | 56.53 | 134.611 | 0.1 | 192303.5 / 2.77 | 25939.9 | 359366.9 / 0.122 | 0.1 | 93664.5 (0.784) | 45.89 |
| `honk_tun_direct` | 36.0 | 43.88 | 96.94 | 56.519 | 158.1 | 130422.9 / 3.27 | 29739.0 | 149766.9 / 0.363 | 109.0 | 70024.3 (1.031) | 72.02 |
| `honk_tun_redirect_direct` | 64.0 | 44.34 | 49.33 | 75.395 | 80.9 | 128566.9 / 2.35 | 10174.6 | 142642.6 / 0.369 | 107.6 | 81924.8 (0.494) | 49.33 |
| `honk_tproxy_direct` | 37.6 | 40.3 | 52.18 | 73.118 | 77.4 | 136013.1 / 2.19 | 9826.2 | 143610.6 / 0.319 | 91.0 | 74763.9 (0.605) | 51.21 |
| `singbox_ebpf_socket_assign_direct` | 144.3 | 64.94 | 118.53 | 75.526 | 85.6 | 124407.3 / 2.82 | 4670.0 | 81074.4 / 0.857 | 161.5 | 38303.4 (1.062) | 107.2 |
| `singbox_tun_go_direct` | 174.1 | 62.28 | 88.22 | 74.771 | 84.7 | 116439.9 / 2.91 | 3907.4 | 95158.8 / 0.575 | 58.0 | 36579.8 (0.78) | 88.22 |
| `singbox_tun_go_pure_direct` | 49.9 | 61.23 | 236.85 | 21.193 | 101.4 | 83343.3 / 2.31 | 5007.4 | 109660.5 / 0.574 | 57.2 | 68933.0 (0.793) | 90.39 |
| `concord_tproxy_direct` | 22.6 | 17.55 | 27.05 | 72.317 | 81.0 | 126574.4 / 2.38 | 6529.2 | 139073.8 / 0.304 | 109.6 | 69450.2 (0.577) | 19.19 |
| `concord_tun_system_direct` | 24.7 | 18.84 | 48.21 | 55.75 | 159.4 | 126182.6 / 3.22 | 20459.8 | 137917.3 / 0.398 | 107.0 | 70684.2 (0.653) | 24.02 |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 134.61G / 192.3k / 56.5M | 75.53G / 124.4k / 118.5M | 74.77G / 116.4k / 88.2M | 72.32G / 126.6k / 27.1M | 55.75G / 126.2k / 48.2M |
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
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +78.2% (honk better) | +54.6% (honk better) | -52.3% (honk better) |
| Direct (honk eBPF vs honk TUN) | +138.2% (honk better) | +47.4% (honk better) | -41.7% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +1.1% (honk better) | +7.5% (honk better) | +92.9% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -24.4% (sing-box better) | +12.0% (honk better) | +9.9% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +0.8% (honk better) | +10.4% (honk better) | -44.1% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +166.7% (honk better) | +56.5% (honk better) | -59.1% (honk better) |
| Direct (honk TUN vs concord TUN system) | +1.4% (honk better) | +3.4% (honk better) | +101.1% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +80.0% (honk better) | +65.2% (honk better) | -35.9% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +86.1% (honk better) | +51.9% (honk better) | +109.0% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +141.5% (honk better) | +52.4% (honk better) | +17.3% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Gbps" 0 --> 169
  bar [134.611, 56.519, 75.395, 73.118, 75.526, 74.771, 21.193, 72.317, 55.75]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "MiB" 0 --> 296
  bar [56.53, 96.94, 49.33, 52.18, 118.53, 88.22, 236.85, 27.05, 48.21]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Req/sec" 0 --> 230764
  bar [192303.5, 130422.9, 128566.9, 136013.1, 124407.3, 116439.9, 83343.3, 126574.4, 126182.6]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1788 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 772 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 316, `ns_proxy.Tcp.RetransSegs` 8 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 43797, `ns_proxy.Tcp.RetransSegs` 106362, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 973 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 68311, `ns_proxy.Tcp.RetransSegs` 81302, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 4881, `ns_proxy.Tcp.RetransSegs` 3 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1799, `ns_proxy.Tcp.RetransSegs` 4958 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 435, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 78480, `ns_proxy.Tcp.RetransSegs` 97656, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 450 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3566 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 140 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 111511, `ns_proxy.Tcp.RetransSegs` 79623 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 713 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4, `ns_proxy.Tcp.RetransSegs` 6 |
