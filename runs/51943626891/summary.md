# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.43 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 91.7 | 44.44 | 54.7 | 128.823 | 0.1 | 186488.1 / 2.69 | 30848.2 | 363221.0 / 0.125 | 0.2 | 85719.0 (0.787) | 45.12 |
| `honk_tun_direct` | 37.2 | 42.98 | 96.77 | 52.531 | 157.2 | 123382.5 / 3.75 | 29452.6 | 142505.2 / 0.369 | 107.6 | 68429.5 (1.084) | 73.26 |
| `honk_tun_redirect_direct` | 65.7 | 43.71 | 48.83 | 65.27 | 74.8 | 122574.5 / 2.5 | 22003.6 | 137448.5 / 0.389 | 104.9 | 78327.2 (0.509) | 48.77 |
| `honk_tproxy_direct` | 26.6 | 39.76 | 52.63 | 65.664 | 73.2 | 128494.3 / 2.33 | 21414.0 | 136992.2 / 0.327 | 87.6 | 73145.0 (0.598) | 52.41 |
| `singbox_ebpf_socket_assign_direct` | 149.7 | 64.38 | 116.81 | 65.002 | 81.9 | 117948.6 / 2.98 | 7544.0 | 76367.3 / 0.978 | 158.8 | 36052.8 (1.111) | 105.73 |
| `singbox_tun_go_direct` | 175.1 | 61.9 | 86.0 | 63.328 | 84.0 | 110354.1 / 3.06 | 6162.3 | 92066.2 / 0.486 | 56.9 | 35179.0 (0.868) | 86.0 |
| `singbox_tun_go_pure_direct` | 53.0 | 61.21 | 234.23 | 18.769 | 101.4 | 73291.6 / 2.59 | 8732.9 | 106176.9 / 0.288 | 56.0 | 66472.1 (0.839) | 87.9 |
| `concord_tproxy_direct` | 23.0 | 17.86 | 19.23 | 64.402 | 78.1 | 119786.8 / 2.52 | 11119.8 | 132191.6 / 0.333 | 103.9 | 68126.7 (0.615) | 19.22 |
| `concord_tun_system_direct` | 23.9 | 18.64 | 47.75 | 51.725 | 157.8 | 120746.2 / 3.48 | 20042.3 | 133257.2 / 0.379 | 105.0 | 67603.8 (0.686) | 24.73 |
| `honk_vless_tls` | 85.5 | 46.14 | 58.73 | 28.295 | 135.8 | 87147.0 / 3.38 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 151.1 | 66.42 | 108.55 | 17.73 | 123.6 | 76958.4 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 133.0 | 63.27 | 101.0 | 17.717 | 126.1 | 72772.3 / 4.26 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.9 | 20.96 | 26.94 | 17.692 | 180.0 | 85778.3 / 3.26 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.1 | 22.5 | 59.84 | 12.784 | 194.2 | 79233.3 / 3.29 | - | - | - | - | - |
| `honk_anytls` | 102.5 | 46.57 | 67.3 | 22.999 | 159.9 | 86503.3 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 149.1 | 66.47 | 94.04 | 18.605 | 143.0 | 71080.8 / 4.33 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 120.0 | 63.38 | 86.22 | 18.241 | 144.4 | 68167.6 / 4.54 | - | - | - | - | - |
| `honk_naive` | 100.7 | 48.92 | 70.38 | 15.122 | 127.1 | 88992.8 / 2.69 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 84.5 | 48.44 | 85.15 | 14.089 | 156.8 | 85571.8 / 3.09 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 128.82G / 186.5k / 54.7M | 65.00G / 117.9k / 116.8M | 63.33G / 110.4k / 86.0M | 64.40G / 119.8k / 19.2M | 51.73G / 120.7k / 47.8M |
| **VLESS+TLS** | 28.30G / 87.1k / 58.7M | 17.73G / 77.0k / 108.5M | 17.72G / 72.8k / 101.0M | 17.69G / 85.8k / 26.9M | 12.78G / 79.2k / 59.8M |
| **VLESS+Vision** | - | - | - | - | - |
| **SS AEAD** | - | - | - | - | - |
| **SS-2022** | - | - | - | - | - |
| **Snell v6** | - | - | - | - | - |
| **Hysteria2** | - | - | - | - | - |
| **Trojan+TLS** | - | - | - | - | - |
| **VMess** | - | - | - | - | - |
| **AnyTLS** | 23.00G / 86.5k / 67.3M | 18.61G / 71.1k / 94.0M | 18.24G / 68.2k / 86.2M | - | - |
| **TUIC** | - | - | - | - | - |
| **Naive** | 15.12G / 89.0k / 70.4M | - | - | - | - |
| **TrustTunnel H2** | 14.09G / 85.6k / 85.2M | - | - | - | - |
| **TrustTunnel H3** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +98.2% (honk better) | +58.1% (honk better) | -53.2% (honk better) |
| Direct (honk eBPF vs honk TUN) | +145.2% (honk better) | +51.1% (honk better) | -43.5% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +2.0% (honk better) | +7.3% (honk better) | +173.7% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -17.0% (sing-box better) | +11.8% (honk better) | +12.5% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +3.1% (honk better) | +11.1% (honk better) | -43.2% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +179.9% (honk better) | +68.3% (honk better) | -58.7% (honk better) |
| Direct (honk TUN vs concord TUN system) | +1.6% (honk better) | +2.2% (honk better) | +102.7% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +103.4% (honk better) | +69.0% (honk better) | -36.4% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +59.6% (honk better) | +13.2% (honk better) | -45.9% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +59.7% (honk better) | +19.8% (honk better) | -41.9% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +100.0% (honk better) | +55.7% (honk better) | +184.5% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +149.1% (honk better) | +54.4% (honk better) | +14.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +59.9% (honk better) | +1.6% (honk better) | +118.0% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +121.3% (honk better) | +10.0% (honk better) | -1.9% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "Gbps" 0 --> 162
  bar [128.823, 52.531, 65.27, 65.664, 65.002, 63.328, 18.769, 64.402, 51.725, 28.295, 17.73, 17.717, 17.692, 12.784, 22.999, 18.605, 18.241, 15.122, 14.089]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "MiB" 0 --> 292
  bar [54.7, 96.77, 48.83, 52.63, 116.81, 86.0, 234.23, 19.23, 47.75, 58.73, 108.55, 101.0, 26.94, 59.84, 67.3, 94.04, 86.22, 70.38, 85.15]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "Req/sec" 0 --> 223785
  bar [186488.1, 123382.5, 122574.5, 128494.3, 117948.6, 110354.1, 73291.6, 119786.8, 120746.2, 87147.0, 76958.4, 72772.3, 85778.3, 79233.3, 86503.3, 71080.8, 68167.6, 88992.8, 85571.8]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 25 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 743 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 4 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5445, `ns_proxy.Tcp.RetransSegs` 39853, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 280 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 886, `ns_proxy.Tcp.RetransSegs` 37971, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2564, `ns_proxy.Tcp.RetransSegs` 1107 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 27270, `ns_proxy.Tcp.RetransSegs` 4053 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 587 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1639, `ns_proxy.Tcp.RetransSegs` 17365, `ns_upstream.TcpExt.PruneCalled` 10 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1587 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 209, `ns_proxy.Tcp.RetransSegs` 5 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1187, `ns_proxy.Tcp.RetransSegs` 23089, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 2 |
| `honk_vless_tls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5705, `ns_proxy.Tcp.RetransSegs` 1180, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 343 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6176, `ns_proxy.Tcp.RetransSegs` 1062, `ns_upstream.Tcp.RetransSegs` 4154, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 69, `ns_upstream.Tcp.RetransSegs` 614 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2781, `ns_proxy.Tcp.RetransSegs` 2098, `ns_upstream.Tcp.RetransSegs` 6467 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 23, `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4592, `ns_proxy.Tcp.RetransSegs` 192, `ns_upstream.Tcp.RetransSegs` 109 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3748, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4698, `ns_proxy.Tcp.RetransSegs` 918, `ns_upstream.Tcp.RetransSegs` 38 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 45 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7127, `ns_proxy.Tcp.RetransSegs` 2157, `ns_upstream.Tcp.RetransSegs` 329 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2942, `ns_proxy.Tcp.RetransSegs` 2038, `ns_upstream.Tcp.RetransSegs` 431, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 337, `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 13, `ns_upstream.Tcp.RetransSegs` 186 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1613, `ns_proxy.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 20 |
