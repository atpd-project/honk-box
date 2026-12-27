# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `50.70 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 91.0 | 44.37 | 59.3 | 120.583 | 0.1 | 189468.6 / 2.8 | 30725.0 | 353611.1 / 0.148 | 0.1 | 82951.3 (0.811) | 45.24 |
| `honk_tun_direct` | 36.9 | 44.61 | 96.32 | 51.749 | 158.7 | 124784.5 / 3.51 | 29695.8 | 145818.1 / 0.377 | 109.6 | 66830.0 (0.986) | 72.77 |
| `honk_tun_redirect_direct` | 78.1 | 44.46 | 49.88 | 71.096 | 82.1 | 125159.4 / 2.42 | 21505.5 | 138891.0 / 0.348 | 106.0 | 77868.4 (0.496) | 49.83 |
| `honk_tproxy_direct` | 40.4 | 40.59 | 54.23 | 69.102 | 73.8 | 129980.4 / 2.32 | 22092.3 | 139486.8 / 0.325 | 88.0 | 73434.9 (0.686) | 54.06 |
| `singbox_ebpf_socket_assign_direct` | 133.7 | 65.21 | 113.14 | 69.554 | 84.2 | 119275.7 / 2.94 | 8084.3 | 77290.8 / 0.946 | 158.5 | 36266.3 (1.108) | 104.3 |
| `singbox_tun_go_direct` | 177.9 | 61.37 | 85.32 | 65.891 | 83.4 | 110871.5 / 3.04 | 5855.2 | 93191.3 / 0.323 | 56.8 | 35481.0 (0.84) | 85.32 |
| `singbox_tun_go_pure_direct` | 52.1 | 61.73 | 234.35 | 20.228 | 101.4 | 73996.6 / 2.54 | 8777.3 | 106783.6 / 0.304 | 56.0 | 67986.5 (0.821) | 89.5 |
| `concord_tproxy_direct` | 22.9 | 17.36 | 19.71 | 73.038 | 80.9 | 124316.4 / 2.41 | 11697.4 | 136252.3 / 0.326 | 104.4 | 70526.4 (0.597) | 19.71 |
| `concord_tun_system_direct` | 24.5 | 18.82 | 47.71 | 51.59 | 158.1 | 121809.5 / 3.57 | 19964.8 | 134434.8 / 0.384 | 105.3 | 66371.9 (0.668) | 24.88 |
| `honk_vless_tls` | 87.8 | 50.07 | 63.59 | 28.478 | 137.2 | 88015.9 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 148.3 | 66.13 | 106.83 | 18.156 | 124.2 | 78308.1 / 4.01 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 133.1 | 63.46 | 99.21 | 18.134 | 125.8 | 74488.5 / 4.19 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.2 | 21.02 | 26.89 | 18.341 | 181.3 | 86980.0 / 3.18 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 23.9 | 22.29 | 59.57 | 12.959 | 193.5 | 79513.0 / 3.28 | - | - | - | - | - |
| `honk_vless_vision` | 91.1 | 49.18 | 64.09 | 27.919 | 136.2 | 87950.8 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 134.5 | 66.36 | 110.6 | 17.756 | 134.8 | 77483.3 / 3.98 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 136.7 | 62.72 | 99.0 | 16.415 | 137.6 | 72198.6 / 4.28 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 25.3 | 21.21 | 27.19 | 16.98 | 179.9 | 83736.9 / 3.36 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 27.2 | 22.38 | 60.01 | 13.11 | 195.0 | 77668.1 / 3.36 | - | - | - | - | - |
| `honk_ss_aead` | 93.1 | 46.77 | 57.48 | 29.765 | 137.9 | 85279.4 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 146.1 | 65.0 | 87.22 | 17.535 | 124.0 | 77934.8 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 119.9 | 61.82 | 79.2 | 17.549 | 123.4 | 74025.5 / 4.07 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.3 | 19.2 | 22.4 | 27.719 | 150.0 | 84767.7 / 3.35 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.1 | 20.8 | 58.46 | 17.843 | 183.6 | 78555.3 / 3.31 | - | - | - | - | - |
| `honk_ss_2022` | 93.9 | 48.07 | 70.97 | 28.611 | 136.0 | 84280.2 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 137.7 | 65.55 | 88.81 | 18.442 | 124.0 | 75792.0 / 3.89 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 135.1 | 62.64 | 80.64 | 18.415 | 125.6 | 72046.2 / 4.12 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.8 | 19.55 | 23.47 | 28.07 | 138.3 | 84007.9 / 3.38 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.7 | 20.48 | 58.18 | 17.488 | 184.3 | 77593.4 / 3.37 | - | - | - | - | - |
| `honk_snell_v6` | 105.8 | 47.69 | 63.14 | 21.286 | 147.0 | 63787.7 / 4.16 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 150.2 | 65.7 | 86.61 | 14.933 | 176.8 | 58946.9 / 5.2 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 123.0 | 62.52 | 77.58 | 14.746 | 176.5 | 56478.8 / 5.51 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.4 | 19.26 | 23.59 | 20.593 | 155.0 | 60646.3 / 4.51 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.5 | 20.6 | 58.12 | 13.81 | 182.3 | 56556.4 / 4.9 | - | - | - | - | - |
| `honk_hy2` | 101.6 | 49.29 | 86.62 | 6.171 | 118.6 | 76920.8 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 151.3 | 68.78 | 111.8 | 3.61 | 128.2 | 67104.2 / 3.9 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 122.2 | 65.88 | 101.27 | 3.488 | 129.1 | 65039.9 / 3.97 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.9 | 22.14 | 43.82 | 3.346 | 119.8 | 74193.6 / 3.29 | - | - | - | - | - |
| `concord_tun_system_hy2` | 26.2 | 23.11 | 78.61 | 2.985 | 130.7 | 66944.7 / 3.56 | - | - | - | - | - |
| `honk_trojan` | 90.1 | 49.89 | 63.09 | 27.695 | 135.3 | 87037.1 / 3.36 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 135.9 | 66.07 | 106.57 | 17.746 | 124.3 | 76588.5 / 4.09 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 137.4 | 62.61 | 100.56 | 17.417 | 123.6 | 73520.8 / 4.25 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.3 | 20.89 | 26.68 | 17.91 | 180.4 | 85982.2 / 3.34 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.5 | 22.14 | 59.71 | 13.35 | 194.8 | 80192.1 / 3.24 | - | - | - | - | - |
| `honk_vmess` | 88.5 | 48.38 | 63.11 | 19.712 | 142.3 | 81614.3 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 134.0 | 65.56 | 104.3 | 16.716 | 117.4 | 75350.0 / 4.0 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 121.0 | 62.39 | 101.93 | 16.128 | 120.1 | 72298.4 / 4.14 | - | - | - | - | - |
| `honk_anytls` | 100.1 | 49.79 | 70.33 | 22.276 | 158.4 | 87358.6 / 3.18 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 147.6 | 66.2 | 94.01 | 18.678 | 143.6 | 71806.9 / 4.31 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 119.4 | 63.67 | 85.9 | 17.653 | 146.3 | 67227.6 / 4.53 | - | - | - | - | - |
| `honk_tuic` | 87.3 | 49.43 | 86.46 | 5.145 | 113.0 | 77882.0 / 3.17 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 149.9 | 67.57 | 112.26 | 3.551 | 127.8 | 67481.3 / 3.87 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 134.4 | 64.71 | 103.44 | 3.498 | 128.6 | 64983.1 / 3.98 | - | - | - | - | - |
| `honk_naive` | 99.1 | 51.03 | 69.77 | 14.491 | 126.4 | 87902.7 / 2.71 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 90.3 | 49.37 | 57.56 | 13.815 | 157.5 | 84966.8 / 3.15 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 93.8 | 51.5 | 135.78 | 4.484 | 70.9 | 74699.9 / 3.51 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 120.58G / 189.5k / 59.3M | 69.55G / 119.3k / 113.1M | 65.89G / 110.9k / 85.3M | 73.04G / 124.3k / 19.7M | 51.59G / 121.8k / 47.7M |
| **VLESS+TLS** | 28.48G / 88.0k / 63.6M | 18.16G / 78.3k / 106.8M | 18.13G / 74.5k / 99.2M | 18.34G / 87.0k / 26.9M | 12.96G / 79.5k / 59.6M |
| **VLESS+Vision** | 27.92G / 88.0k / 64.1M | 17.76G / 77.5k / 110.6M | 16.41G / 72.2k / 99.0M | 16.98G / 83.7k / 27.2M | 13.11G / 77.7k / 60.0M |
| **SS AEAD** | 29.77G / 85.3k / 57.5M | 17.54G / 77.9k / 87.2M | 17.55G / 74.0k / 79.2M | 27.72G / 84.8k / 22.4M | 17.84G / 78.6k / 58.5M |
| **SS-2022** | 28.61G / 84.3k / 71.0M | 18.44G / 75.8k / 88.8M | 18.41G / 72.0k / 80.6M | 28.07G / 84.0k / 23.5M | 17.49G / 77.6k / 58.2M |
| **Snell v6** | 21.29G / 63.8k / 63.1M | 14.93G / 58.9k / 86.6M | 14.75G / 56.5k / 77.6M | 20.59G / 60.6k / 23.6M | 13.81G / 56.6k / 58.1M |
| **Hysteria2** | 6.17G / 76.9k / 86.6M | 3.61G / 67.1k / 111.8M | 3.49G / 65.0k / 101.3M | 3.35G / 74.2k / 43.8M | 2.98G / 66.9k / 78.6M |
| **Trojan+TLS** | 27.70G / 87.0k / 63.1M | 17.75G / 76.6k / 106.6M | 17.42G / 73.5k / 100.6M | 17.91G / 86.0k / 26.7M | 13.35G / 80.2k / 59.7M |
| **VMess** | 19.71G / 81.6k / 63.1M | 16.72G / 75.3k / 104.3M | 16.13G / 72.3k / 101.9M | - | - |
| **AnyTLS** | 22.28G / 87.4k / 70.3M | 18.68G / 71.8k / 94.0M | 17.65G / 67.2k / 85.9M | - | - |
| **TUIC** | 5.14G / 77.9k / 86.5M | 3.55G / 67.5k / 112.3M | 3.50G / 65.0k / 103.4M | - | - |
| **Naive** | 14.49G / 87.9k / 69.8M | - | - | - | - |
| **TrustTunnel H2** | 13.81G / 85.0k / 57.6M | - | - | - | - |
| **TrustTunnel H3** | 4.48G / 74.7k / 135.8M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +73.4% (honk better) | +58.8% (honk better) | -47.6% (honk better) |
| Direct (honk eBPF vs honk TUN) | +133.0% (honk better) | +51.8% (honk better) | -38.4% (honk better) |
| Direct (honk TProxy vs concord TProxy) | -5.4% (concord better) | +4.6% (honk better) | +175.1% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -21.5% (sing-box better) | +12.5% (honk better) | +12.9% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +7.9% (honk better) | +12.9% (honk better) | -41.5% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +155.8% (honk better) | +68.6% (honk better) | -58.9% (honk better) |
| Direct (honk TUN vs concord TUN system) | +0.3% (honk better) | +2.4% (honk better) | +101.9% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +83.0% (honk better) | +70.9% (honk better) | -30.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +56.9% (honk better) | +12.4% (honk better) | -40.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +57.0% (honk better) | +18.2% (honk better) | -35.9% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +57.2% (honk better) | +13.5% (honk better) | -42.1% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +70.1% (honk better) | +21.8% (honk better) | -35.3% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +69.7% (honk better) | +9.4% (honk better) | -34.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +69.6% (honk better) | +15.2% (honk better) | -27.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +55.1% (honk better) | +11.2% (honk better) | -20.1% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +55.4% (honk better) | +17.0% (honk better) | -12.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +42.5% (honk better) | +8.2% (honk better) | -27.1% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +44.4% (honk better) | +12.9% (honk better) | -18.6% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +70.9% (honk better) | +14.6% (honk better) | -22.5% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +76.9% (honk better) | +18.3% (honk better) | -14.5% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +65.1% (honk better) | +52.4% (honk better) | +200.9% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +133.7% (honk better) | +55.5% (honk better) | +24.3% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +55.3% (honk better) | +1.2% (honk better) | +136.5% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +119.8% (honk better) | +10.7% (honk better) | +6.7% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +64.4% (honk better) | +5.0% (honk better) | +135.7% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +113.0% (honk better) | +13.2% (honk better) | +6.8% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +7.4% (honk better) | +0.6% (honk better) | +156.6% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +66.8% (honk better) | +8.6% (honk better) | -1.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | +1.9% (honk better) | +0.3% (honk better) | +202.4% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +63.6% (honk better) | +8.6% (honk better) | +22.0% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +3.4% (honk better) | +5.2% (honk better) | +167.7% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +54.1% (honk better) | +12.8% (honk better) | +8.6% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +84.4% (honk better) | +3.7% (honk better) | +97.7% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +106.7% (honk better) | +14.9% (honk better) | +10.2% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 151
  bar [120.583, 51.749, 71.096, 69.102, 69.554, 65.891, 20.228, 73.038, 51.59, 28.478, 18.156, 18.134, 18.341, 12.959, 27.919, 17.756, 16.415, 16.98, 13.11, 29.765, 17.535, 17.549, 27.719, 17.843, 28.611, 18.442, 18.415, 28.07, 17.488, 21.286, 14.933, 14.746, 20.593, 13.81, 6.171, 3.61, 3.488, 3.346, 2.985, 27.695, 17.746, 17.417, 17.91, 13.35, 19.712, 16.716, 16.128, 22.276, 18.678, 17.653, 5.145, 3.551, 3.498, 14.491, 13.815, 4.484]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 292
  bar [59.3, 96.32, 49.88, 54.23, 113.14, 85.32, 234.35, 19.71, 47.71, 63.59, 106.83, 99.21, 26.89, 59.57, 64.09, 110.6, 99.0, 27.19, 60.01, 57.48, 87.22, 79.2, 22.4, 58.46, 70.97, 88.81, 80.64, 23.47, 58.18, 63.14, 86.61, 77.58, 23.59, 58.12, 86.62, 111.8, 101.27, 43.82, 78.61, 63.09, 106.57, 100.56, 26.68, 59.71, 63.11, 104.3, 101.93, 70.33, 94.01, 85.9, 86.46, 112.26, 103.44, 69.77, 57.56, 135.78]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 227362
  bar [189468.6, 124784.5, 125159.4, 129980.4, 119275.7, 110871.5, 73996.6, 124316.4, 121809.5, 88015.9, 78308.1, 74488.5, 86980.0, 79513.0, 87950.8, 77483.3, 72198.6, 83736.9, 77668.1, 85279.4, 77934.8, 74025.5, 84767.7, 78555.3, 84280.2, 75792.0, 72046.2, 84007.9, 77593.4, 63787.7, 58946.9, 56478.8, 60646.3, 56556.4, 76920.8, 67104.2, 65039.9, 74193.6, 66944.7, 87037.1, 76588.5, 73520.8, 85982.2, 80192.1, 81614.3, 75350.0, 72298.4, 87358.6, 71806.9, 67227.6, 77882.0, 67481.3, 64983.1, 87902.7, 84966.8, 74699.9]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3558 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 816 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 91, `ns_proxy.Tcp.RetransSegs` 2 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 2 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6186, `ns_proxy.Tcp.RetransSegs` 15123, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 189 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 25945, `ns_proxy.Tcp.RetransSegs` 38255, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1380 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2021, `ns_proxy.Tcp.RetransSegs` 2566 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 24 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 52381, `ns_proxy.Tcp.RetransSegs` 24103, `ns_upstream.TcpExt.PruneCalled` 10 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1052 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2147 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2948, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 76790, `ns_proxy.Tcp.RetransSegs` 38661, `ns_upstream.TcpExt.PruneCalled` 7 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 440 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 6 |
| `honk_vless_tls` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5701, `ns_proxy.Tcp.RetransSegs` 1730, `ns_upstream.Tcp.RetransSegs` 22 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 479 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6034, `ns_proxy.Tcp.RetransSegs` 1280, `ns_upstream.Tcp.RetransSegs` 6390, `ns_upstream.TcpExt.PruneCalled` 16 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 659 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2770, `ns_proxy.Tcp.RetransSegs` 1726, `ns_upstream.Tcp.RetransSegs` 5374 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4495, `ns_proxy.Tcp.RetransSegs` 160, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 769 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2701, `ns_proxy.Tcp.RetransSegs` 63, `ns_upstream.Tcp.RetransSegs` 55 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 19 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6139, `ns_proxy.Tcp.RetransSegs` 2817, `ns_upstream.Tcp.RetransSegs` 38 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 345 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6862, `ns_proxy.Tcp.RetransSegs` 1740, `ns_upstream.Tcp.RetransSegs` 4522, `ns_upstream.TcpExt.PruneCalled` 9 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 331 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2917, `ns_proxy.Tcp.RetransSegs` 1797, `ns_upstream.Tcp.RetransSegs` 4037, `ns_upstream.TcpExt.PruneCalled` 21 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2923, `ns_proxy.Tcp.RetransSegs` 169, `ns_upstream.Tcp.RetransSegs` 37 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6026, `ns_proxy.Tcp.RetransSegs` 75, `ns_upstream.Tcp.RetransSegs` 70 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5418, `ns_proxy.Tcp.RetransSegs` 735, `ns_upstream.Tcp.RetransSegs` 22 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 162 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3208, `ns_proxy.Tcp.RetransSegs` 1017, `ns_upstream.Tcp.RetransSegs` 6452 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 324 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1942, `ns_proxy.Tcp.RetransSegs` 1836, `ns_upstream.Tcp.RetransSegs` 6231, `ns_upstream.TcpExt.PruneCalled` 13 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 34 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5203, `ns_proxy.Tcp.RetransSegs` 835, `ns_upstream.Tcp.RetransSegs` 55 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 70 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7130, `ns_proxy.Tcp.RetransSegs` 47, `ns_upstream.Tcp.RetransSegs` 100 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5708, `ns_proxy.Tcp.RetransSegs` 1088, `ns_upstream.Tcp.RetransSegs` 40 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 207 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6852, `ns_proxy.Tcp.RetransSegs` 983, `ns_upstream.Tcp.RetransSegs` 2129 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 8 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3684, `ns_proxy.Tcp.RetransSegs` 1588, `ns_upstream.Tcp.RetransSegs` 3841 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 31 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5197, `ns_proxy.Tcp.RetransSegs` 1240, `ns_upstream.Tcp.RetransSegs` 35 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 324, `ns_upstream.Tcp.RetransSegs` 4 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5072, `ns_proxy.Tcp.RetransSegs` 78, `ns_upstream.Tcp.RetransSegs` 27 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4814, `ns_proxy.Tcp.RetransSegs` 816, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6322, `ns_proxy.Tcp.RetransSegs` 338, `ns_upstream.Tcp.RetransSegs` 31 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2945, `ns_proxy.Tcp.RetransSegs` 320, `ns_upstream.Tcp.RetransSegs` 45 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 10 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5352, `ns_proxy.Tcp.RetransSegs` 790, `ns_upstream.Tcp.RetransSegs` 15 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 19 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5649, `ns_proxy.Tcp.RetransSegs` 149, `ns_upstream.Tcp.RetransSegs` 31 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 284 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3911 |
| `singbox_ebpf_hy2` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 68 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 448, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1444 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 634, `ns_upstream.Tcp.RetransSegs` 21 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 242 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5933, `ns_proxy.Tcp.RetransSegs` 1139, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 443 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6810, `ns_proxy.Tcp.RetransSegs` 2333, `ns_upstream.Tcp.RetransSegs` 5626, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 549 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2960, `ns_proxy.Tcp.RetransSegs` 1473, `ns_upstream.Tcp.RetransSegs` 5426 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4329, `ns_proxy.Tcp.RetransSegs` 162, `ns_upstream.Tcp.RetransSegs` 21 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4789, `ns_proxy.Tcp.RetransSegs` 79, `ns_upstream.Tcp.RetransSegs` 47 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1195 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3106, `ns_proxy.Tcp.RetransSegs` 443, `ns_upstream.Tcp.RetransSegs` 1369 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 240 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6989, `ns_proxy.Tcp.RetransSegs` 970, `ns_upstream.Tcp.RetransSegs` 6171 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 400 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3635, `ns_proxy.Tcp.RetransSegs` 1021, `ns_upstream.Tcp.RetransSegs` 7224 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4505, `ns_proxy.Tcp.RetransSegs` 878, `ns_upstream.Tcp.RetransSegs` 16 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7276, `ns_proxy.Tcp.RetransSegs` 1388, `ns_upstream.Tcp.RetransSegs` 641 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3630, `ns_proxy.Tcp.RetransSegs` 1584, `ns_upstream.Tcp.RetransSegs` 250 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 538, `ns_upstream.Tcp.RetransSegs` 269 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3292 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
| `honk_naive` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 242 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 440 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 5 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 322, `ns_upstream.Tcp.RetransSegs` 14 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 807 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4662, `ns_upstream.Tcp.RetransSegs` 21 |
