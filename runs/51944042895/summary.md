# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.43 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 93.4 | 43.48 | 56.79 | 123.721 | 0.2 | 187254.7 / 2.87 | 30081.2 | 428987.7 / 0.071 | 0.2 | 90381.3 (0.752) | 44.39 |
| `honk_tun_direct` | 36.3 | 43.14 | 97.16 | 54.479 | 157.2 | 124614.2 / 3.55 | 29602.8 | 146103.9 / 0.329 | 105.8 | 69569.2 (0.979) | 70.88 |
| `honk_tun_redirect_direct` | 64.6 | 43.51 | 49.09 | 72.717 | 81.3 | 125089.0 / 2.42 | 21852.4 | 139037.3 / 0.36 | 103.4 | 81519.7 (0.483) | 49.07 |
| `honk_tproxy_direct` | 37.9 | 39.96 | 53.48 | 72.594 | 78.8 | 131240.1 / 2.3 | 21640.4 | 140221.9 / 0.318 | 87.2 | 72848.6 (0.633) | 52.99 |
| `singbox_ebpf_socket_assign_direct` | 148.3 | 65.1 | 115.2 | 71.475 | 84.3 | 120617.8 / 2.98 | 8587.4 | 78904.7 / 0.873 | 158.6 | 36868.2 (1.081) | 105.84 |
| `singbox_tun_go_direct` | 173.8 | 62.11 | 87.12 | 69.046 | 83.8 | 111962.3 / 3.06 | 6172.9 | 93220.9 / 0.694 | 56.5 | 35988.3 (0.779) | 87.12 |
| `singbox_tun_go_pure_direct` | 51.1 | 60.73 | 235.36 | 19.97 | 101.3 | 75142.8 / 2.51 | 8581.1 | 106755.8 / 0.282 | 56.1 | 67918.6 (0.793) | 87.76 |
| `concord_tproxy_direct` | 23.2 | 17.84 | 19.62 | 64.927 | 78.0 | 121569.2 / 2.5 | 11828.8 | 138810.9 / 0.301 | 107.4 | 71260.7 (0.592) | 19.62 |
| `concord_tun_system_direct` | 25.1 | 18.86 | 47.62 | 47.877 | 158.7 | 117598.1 / 3.5 | 19527.0 | 131559.2 / 0.407 | 105.7 | 68313.6 (0.67) | 24.52 |
| `honk_vless_tls` | 95.1 | 48.52 | 63.87 | 23.787 | 136.4 | 86677.7 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 158.3 | 65.77 | 116.38 | 17.054 | 123.5 | 76050.6 / 4.04 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 145.9 | 62.34 | 100.16 | 16.083 | 124.6 | 71878.5 / 4.32 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 25.3 | 21.1 | 27.29 | 16.505 | 179.0 | 85380.7 / 3.28 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 25.2 | 22.27 | 59.64 | 11.894 | 193.6 | 78213.4 / 3.33 | - | - | - | - | - |
| `honk_anytls` | 94.4 | 49.3 | 70.32 | 16.865 | 137.5 | 83882.0 / 3.0 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 157.1 | 66.19 | 94.62 | 16.735 | 143.0 | 68527.6 / 4.56 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 130.9 | 62.94 | 83.25 | 15.549 | 144.9 | 65721.7 / 4.68 | - | - | - | - | - |
| `honk_naive` | 105.7 | 49.04 | 67.03 | 12.218 | 135.2 | 86280.2 / 2.78 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 91.0 | 49.02 | 59.94 | 13.121 | 157.7 | 83606.3 / 3.19 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 123.72G / 187.3k / 56.8M | 71.47G / 120.6k / 115.2M | 69.05G / 112.0k / 87.1M | 64.93G / 121.6k / 19.6M | 47.88G / 117.6k / 47.6M |
| **VLESS+TLS** | 23.79G / 86.7k / 63.9M | 17.05G / 76.1k / 116.4M | 16.08G / 71.9k / 100.2M | 16.50G / 85.4k / 27.3M | 11.89G / 78.2k / 59.6M |
| **VLESS+Vision** | - | - | - | - | - |
| **SS AEAD** | - | - | - | - | - |
| **SS-2022** | - | - | - | - | - |
| **Snell v6** | - | - | - | - | - |
| **Hysteria2** | - | - | - | - | - |
| **Trojan+TLS** | - | - | - | - | - |
| **VMess** | - | - | - | - | - |
| **AnyTLS** | 16.86G / 83.9k / 70.3M | 16.73G / 68.5k / 94.6M | 15.55G / 65.7k / 83.2M | - | - |
| **TUIC** | - | - | - | - | - |
| **Naive** | 12.22G / 86.3k / 67.0M | - | - | - | - |
| **TrustTunnel H2** | 13.12G / 83.6k / 59.9M | - | - | - | - |
| **TrustTunnel H3** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +73.1% (honk better) | +55.2% (honk better) | -50.7% (honk better) |
| Direct (honk eBPF vs honk TUN) | +127.1% (honk better) | +50.3% (honk better) | -41.6% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +11.8% (honk better) | +8.0% (honk better) | +172.6% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -21.1% (sing-box better) | +11.3% (honk better) | +11.5% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +5.3% (honk better) | +11.7% (honk better) | -43.7% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +172.8% (honk better) | +65.8% (honk better) | -58.7% (honk better) |
| Direct (honk TUN vs concord TUN system) | +13.8% (honk better) | +6.0% (honk better) | +104.0% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +79.2% (honk better) | +67.2% (honk better) | -34.8% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +39.5% (honk better) | +14.0% (honk better) | -45.1% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +47.9% (honk better) | +20.6% (honk better) | -36.2% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +90.6% (honk better) | +54.0% (honk better) | +189.4% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +158.4% (honk better) | +59.2% (honk better) | +19.3% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +44.1% (honk better) | +1.5% (honk better) | +134.0% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +100.0% (honk better) | +10.8% (honk better) | +7.1% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "Gbps" 0 --> 155
  bar [123.721, 54.479, 72.717, 72.594, 71.475, 69.046, 19.97, 64.927, 47.877, 23.787, 17.054, 16.083, 16.505, 11.894, 16.865, 16.735, 15.549, 12.218, 13.121]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "MiB" 0 --> 294
  bar [56.79, 97.16, 49.09, 53.48, 115.2, 87.12, 235.36, 19.62, 47.62, 63.87, 116.38, 100.16, 27.29, 59.64, 70.32, 94.62, 83.25, 67.03, 59.94]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_naive", "honk_trusttunnel_h2"]
  y-axis "Req/sec" 0 --> 224705
  bar [187254.7, 124614.2, 125089.0, 131240.1, 120617.8, 111962.3, 75142.8, 121569.2, 117598.1, 86677.7, 76050.6, 71878.5, 85380.7, 78213.4, 83882.0, 68527.6, 65721.7, 86280.2, 83606.3]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2126 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 57 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 121, `ns_proxy.Tcp.RetransSegs` 4 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1160, `ns_proxy.Tcp.RetransSegs` 25231, `ns_upstream.TcpExt.PruneCalled` 6 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 187 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1161, `ns_proxy.Tcp.RetransSegs` 25495, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1820, `ns_proxy.Tcp.RetransSegs` 548 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 808, `ns_proxy.Tcp.RetransSegs` 2237 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 36 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 943, `ns_proxy.Tcp.RetransSegs` 23487, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 990 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3233 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1944 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 41086, `ns_proxy.Tcp.RetransSegs` 21252, `ns_upstream.TcpExt.PruneCalled` 5 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 395 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 724, `ns_proxy.Tcp.RetransSegs` 3 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5159, `ns_proxy.Tcp.RetransSegs` 1219, `ns_upstream.Tcp.RetransSegs` 21 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 84 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6392, `ns_proxy.Tcp.RetransSegs` 1230, `ns_upstream.Tcp.RetransSegs` 4489, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 440 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2657, `ns_proxy.Tcp.RetransSegs` 1328, `ns_upstream.Tcp.RetransSegs` 3398, `ns_upstream.TcpExt.PruneCalled` 26 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4177, `ns_proxy.Tcp.RetransSegs` 195, `ns_upstream.Tcp.RetransSegs` 27 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3436, `ns_proxy.Tcp.RetransSegs` 83, `ns_upstream.Tcp.RetransSegs` 47 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4768, `ns_proxy.Tcp.RetransSegs` 970, `ns_upstream.Tcp.RetransSegs` 11 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 2 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6814, `ns_proxy.Tcp.RetransSegs` 1558, `ns_upstream.Tcp.RetransSegs` 245 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 82, `ns_upstream.Tcp.RetransSegs` 10 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2845, `ns_proxy.Tcp.RetransSegs` 2224, `ns_upstream.Tcp.RetransSegs` 174 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6, `ns_upstream.Tcp.RetransSegs` 47 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 335, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 18 |
