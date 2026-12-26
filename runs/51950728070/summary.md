# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.46 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 81.8 | 44.44 | 59.23 | 125.711 | 0.1 | 187077.3 / 3.07 | 30453.9 | 350687.2 / 0.13 | 0.2 | 89089.0 (0.783) | 45.25 |
| `honk_tun_direct` | 38.0 | 43.55 | 97.55 | 52.694 | 156.6 | 124133.0 / 3.39 | 29478.3 | 141458.6 / 0.357 | 102.8 | 69303.2 (0.968) | 73.98 |
| `honk_tun_redirect_direct` | 65.7 | 43.91 | 49.44 | 66.07 | 78.4 | 124762.9 / 2.44 | 21398.7 | 137904.6 / 0.385 | 105.7 | 77651.8 (0.514) | 49.4 |
| `honk_tproxy_direct` | 39.2 | 40.06 | 53.57 | 69.214 | 76.4 | 130867.9 / 2.31 | 22034.6 | 140376.8 / 0.308 | 87.3 | 74389.6 (0.604) | 43.48 |
| `singbox_ebpf_socket_assign_direct` | 147.4 | 65.26 | 118.34 | 71.786 | 81.4 | 121606.9 / 2.92 | 8575.4 | 79571.9 / 0.86 | 157.1 | 37114.3 (1.045) | 107.99 |
| `singbox_tun_go_direct` | 160.9 | 60.76 | 85.67 | 70.704 | 90.1 | 112896.7 / 3.06 | 6211.1 | 93551.7 / 0.73 | 56.4 | 36366.8 (0.784) | 85.67 |
| `singbox_tun_go_pure_direct` | 50.5 | 61.34 | 235.78 | 20.291 | 101.3 | 75993.1 / 2.48 | 8973.8 | 108517.0 / 0.304 | 56.2 | 66171.2 (0.859) | 89.0 |
| `concord_tproxy_direct` | 22.7 | 17.77 | 27.22 | 65.099 | 77.1 | 122473.8 / 2.51 | 11924.9 | 136457.3 / 0.312 | 106.9 | 70578.9 (0.615) | 19.33 |
| `concord_tun_system_direct` | 23.9 | 18.93 | 47.99 | 50.495 | 156.9 | 119968.9 / 3.6 | 19930.7 | 133142.8 / 0.407 | 105.8 | 66605.1 (0.655) | 25.22 |
| `honk_anytls` | 93.6 | 49.52 | 69.79 | 18.865 | 140.7 | 85271.1 / 3.31 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 151.0 | 66.53 | 93.23 | 17.892 | 143.0 | 71004.8 / 4.37 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 122.5 | 63.57 | 84.2 | 17.54 | 144.5 | 67777.8 / 4.6 | - | - | - | - | - |
| `honk_naive` | 97.3 | 49.87 | 65.14 | 13.424 | 134.1 | 88203.9 / 2.69 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 93.9 | 46.87 | 56.11 | 14.845 | 158.8 | 85995.1 / 3.09 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 125.71G / 187.1k / 59.2M | 71.79G / 121.6k / 118.3M | 70.70G / 112.9k / 85.7M | 65.10G / 122.5k / 27.2M | 50.49G / 120.0k / 48.0M |
| **VLESS+TLS** | - | - | - | - | - |
| **VLESS+Vision** | - | - | - | - | - |
| **SS AEAD** | - | - | - | - | - |
| **SS-2022** | - | - | - | - | - |
| **Snell v6** | - | - | - | - | - |
| **Hysteria2** | - | - | - | - | - |
| **Trojan+TLS** | - | - | - | - | - |
| **VMess** | - | - | - | - | - |
| **AnyTLS** | 18.86G / 85.3k / 69.8M | 17.89G / 71.0k / 93.2M | 17.54G / 67.8k / 84.2M | - | - |
| **TUIC** | - | - | - | - | - |
| **Naive** | 13.42G / 88.2k / 65.1M | - | - | - | - |
| **TrustTunnel H2** | 14.85G / 86.0k / 56.1M | - | - | - | - |
| **TrustTunnel H3** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +75.1% (honk better) | +53.8% (honk better) | -49.9% (honk better) |
| Direct (honk eBPF vs honk TUN) | +138.6% (honk better) | +50.7% (honk better) | -39.3% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +6.3% (honk better) | +6.9% (honk better) | +96.8% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -25.5% (sing-box better) | +10.0% (honk better) | +13.9% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | -6.6% (sing-box better) | +10.5% (honk better) | -42.3% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +159.7% (honk better) | +63.3% (honk better) | -58.6% (honk better) |
| Direct (honk TUN vs concord TUN system) | +4.4% (honk better) | +3.5% (honk better) | +103.3% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +77.8% (honk better) | +65.7% (honk better) | -30.9% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +93.1% (honk better) | +52.7% (honk better) | +117.6% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +149.0% (honk better) | +55.9% (honk better) | +23.4% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "Gbps" 0 --> 158
  bar [125.711, 52.694, 66.07, 69.214, 71.786, 70.704, 20.291, 65.099, 50.495, 18.865, 17.892, 17.54, 13.424, 14.845]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "MiB" 0 --> 294
  bar [59.23, 97.55, 49.44, 53.57, 118.34, 85.67, 235.78, 27.22, 47.99, 69.79, 93.23, 84.2, 65.14, 56.11]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "Req/sec" 0 --> 224492
  bar [187077.3, 124133.0, 124762.9, 130867.9, 121606.9, 112896.7, 75993.1, 122473.8, 119968.9, 85271.1, 71004.8, 67777.8, 88203.9, 85995.1]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1030 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 57 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 8 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1357, `ns_proxy.Tcp.RetransSegs` 26326 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1047, `ns_proxy.Tcp.RetransSegs` 21995, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1146 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 729, `ns_proxy.Tcp.RetransSegs` 8599 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1694, `ns_proxy.Tcp.RetransSegs` 12845, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 495 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2135 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 351, `ns_proxy.Tcp.RetransSegs` 20 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1117, `ns_proxy.Tcp.RetransSegs` 28264, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 395 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4, `ns_proxy.Tcp.RetransSegs` 7 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4638, `ns_proxy.Tcp.RetransSegs` 793, `ns_upstream.Tcp.RetransSegs` 13 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7652, `ns_proxy.Tcp.RetransSegs` 1970, `ns_upstream.Tcp.RetransSegs` 355 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 4 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2402, `ns_proxy.Tcp.RetransSegs` 1428, `ns_upstream.Tcp.RetransSegs` 372 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 4, `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 377, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 30 |
