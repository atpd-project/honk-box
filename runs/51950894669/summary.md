# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.46 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 98.6 | 44.39 | 53.57 | 131.777 | 0.1 | 186936.4 / 2.8 | 30750.4 | 363414.8 / 0.133 | 0.1 | 95917.3 (0.795) | 45.4 |
| `honk_tun_direct` | 36.5 | 43.61 | 98.13 | 54.732 | 156.9 | 125047.1 / 3.41 | 29903.1 | 140454.5 / 0.355 | 102.5 | 68857.0 (0.954) | 75.26 |
| `honk_tun_redirect_direct` | 64.9 | 43.83 | 49.38 | 73.721 | 81.6 | 126528.5 / 2.38 | 21630.9 | 139814.8 / 0.396 | 102.9 | 78934.6 (0.48) | 49.35 |
| `honk_tproxy_direct` | 39.2 | 40.59 | 53.8 | 68.736 | 74.2 | 130151.3 / 2.33 | 21322.0 | 140153.3 / 0.328 | 86.9 | 73753.4 (0.651) | 53.36 |
| `singbox_ebpf_socket_assign_direct` | 139.2 | 65.12 | 114.4 | 69.01 | 82.1 | 120287.5 / 2.95 | 7851.0 | 77080.8 / 0.937 | 158.9 | 36036.3 (1.082) | 104.89 |
| `singbox_tun_go_direct` | 163.2 | 61.57 | 86.25 | 68.949 | 85.7 | 112122.1 / 3.05 | 6431.4 | 93709.0 / 0.331 | 56.3 | 35928.2 (0.789) | 86.25 |
| `singbox_tun_go_pure_direct` | 50.8 | 61.49 | 234.59 | 20.396 | 101.3 | 76125.4 / 2.48 | 8744.2 | 108176.7 / 0.377 | 55.8 | 66580.9 (0.844) | 89.1 |
| `concord_tproxy_direct` | 22.7 | 17.57 | 26.91 | 69.616 | 78.5 | 123650.2 / 2.45 | 11704.4 | 135317.2 / 0.322 | 103.8 | 70132.9 (0.6) | 19.01 |
| `concord_tun_system_direct` | 22.8 | 18.72 | 47.77 | 54.211 | 158.4 | 121638.0 / 3.48 | 20173.3 | 135287.5 / 0.391 | 105.4 | 67274.7 (0.663) | 25.11 |
| `honk_anytls` | 87.9 | 48.99 | 70.97 | 23.215 | 157.5 | 86914.4 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 148.6 | 66.2 | 93.57 | 18.862 | 143.4 | 72500.3 / 4.28 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 133.5 | 63.47 | 85.71 | 18.315 | 144.7 | 68380.1 / 4.48 | - | - | - | - | - |
| `honk_naive` | 86.7 | 49.47 | 68.28 | 15.568 | 126.6 | 89289.9 / 2.68 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 87.0 | 49.29 | 61.35 | 15.196 | 159.6 | 86154.7 / 3.09 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 131.78G / 186.9k / 53.6M | 69.01G / 120.3k / 114.4M | 68.95G / 112.1k / 86.2M | 69.62G / 123.7k / 26.9M | 54.21G / 121.6k / 47.8M |
| **VLESS+TLS** | - | - | - | - | - |
| **VLESS+Vision** | - | - | - | - | - |
| **SS AEAD** | - | - | - | - | - |
| **SS-2022** | - | - | - | - | - |
| **Snell v6** | - | - | - | - | - |
| **Hysteria2** | - | - | - | - | - |
| **Trojan+TLS** | - | - | - | - | - |
| **VMess** | - | - | - | - | - |
| **AnyTLS** | 23.21G / 86.9k / 71.0M | 18.86G / 72.5k / 93.6M | 18.32G / 68.4k / 85.7M | - | - |
| **TUIC** | - | - | - | - | - |
| **Naive** | 15.57G / 89.3k / 68.3M | - | - | - | - |
| **TrustTunnel H2** | 15.20G / 86.2k / 61.4M | - | - | - | - |
| **TrustTunnel H3** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +91.0% (honk better) | +55.4% (honk better) | -53.2% (honk better) |
| Direct (honk eBPF vs honk TUN) | +140.8% (honk better) | +49.5% (honk better) | -45.4% (honk better) |
| Direct (honk TProxy vs concord TProxy) | -1.3% (concord better) | +5.3% (honk better) | +99.9% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -20.6% (sing-box better) | +11.5% (honk better) | +13.8% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +6.9% (honk better) | +12.8% (honk better) | -42.7% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +168.3% (honk better) | +64.3% (honk better) | -58.2% (honk better) |
| Direct (honk TUN vs concord TUN system) | +1.0% (honk better) | +2.8% (honk better) | +105.4% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +91.1% (honk better) | +66.7% (honk better) | -37.9% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +89.3% (honk better) | +51.2% (honk better) | +99.1% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +143.1% (honk better) | +53.7% (honk better) | +12.1% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "Gbps" 0 --> 165
  bar [131.777, 54.732, 73.721, 68.736, 69.01, 68.949, 20.396, 69.616, 54.211, 23.215, 18.862, 18.315, 15.568, 15.196]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "MiB" 0 --> 293
  bar [53.57, 98.13, 49.38, 53.8, 114.4, 86.25, 234.59, 26.91, 47.77, 70.97, 93.57, 85.71, 68.28, 61.35]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "Req/sec" 0 --> 224323
  bar [186936.4, 125047.1, 126528.5, 130151.3, 120287.5, 112122.1, 76125.4, 123650.2, 121638.0, 86914.4, 72500.3, 68380.1, 89289.9, 86154.7]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 49237 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 135 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 7 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1286, `ns_proxy.Tcp.RetransSegs` 30868, `ns_upstream.TcpExt.PruneCalled` 7 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 139 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1111, `ns_proxy.Tcp.RetransSegs` 35327, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6444 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 859, `ns_proxy.Tcp.RetransSegs` 6254 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 319, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 977, `ns_proxy.Tcp.RetransSegs` 29148, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 180 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2268 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3016 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1063, `ns_proxy.Tcp.RetransSegs` 34490 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 395 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 30 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5162, `ns_proxy.Tcp.RetransSegs` 1034, `ns_upstream.Tcp.RetransSegs` 13 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7028, `ns_proxy.Tcp.RetransSegs` 1364, `ns_upstream.Tcp.RetransSegs` 355 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2608, `ns_proxy.Tcp.RetransSegs` 1210, `ns_upstream.Tcp.RetransSegs` 330 |
| `honk_naive` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 7 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 270, `ns_upstream.Tcp.RetransSegs` 6 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 103 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 293, `ns_upstream.Tcp.RetransSegs` 22 |
