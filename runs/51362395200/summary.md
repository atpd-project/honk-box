# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `47.71 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 91.9 | 43.18 | 56.02 | 133.515 | 0.1 | 189879.8 / 2.93 | 30101.1 | 360177.4 / 0.13 | 0.1 | 92423.7 (0.794) | 44.3 |
| `honk_tun_direct` | 36.6 | 42.24 | 80.68 | 51.162 | 156.4 | 125770.8 / 3.44 | 30418.2 | 141928.5 / 0.355 | 103.2 | 69881.8 (0.946) | 57.02 |
| `honk_tun_redirect_direct` | 64.0 | 42.84 | 47.21 | 61.813 | 76.4 | 124350.4 / 2.5 | 20532.3 | 142439.8 / 0.393 | 103.5 | 75629.4 (0.55) | 47.21 |
| `honk_tproxy_direct` | 40.8 | 38.69 | 49.63 | 61.128 | 73.3 | 130411.0 / 2.39 | 21192.8 | 139904.7 / 0.315 | 86.6 | 71521.2 (0.77) | 48.85 |
| `singbox_ebpf_socket_assign_direct` | 148.3 | 64.9 | 116.32 | 72.097 | 84.6 | 124039.6 / 2.81 | 7835.1 | 80449.8 / 0.856 | 155.9 | 37554.2 (1.078) | 107.33 |
| `singbox_tun_go_direct` | 174.0 | 61.46 | 88.18 | 66.765 | 85.2 | 113836.4 / 3.03 | 6017.2 | 95441.3 / 0.583 | 56.2 | 35838.6 (0.764) | 88.18 |
| `singbox_tun_go_pure_direct` | 51.1 | 62.19 | 236.13 | 19.156 | 101.3 | 75046.2 / 2.51 | 8817.2 | 108078.4 / 0.281 | 56.3 | 67844.7 (0.83) | 89.54 |
| `concord_tproxy_direct` | 22.6 | 17.95 | 19.8 | 66.958 | 76.6 | 124236.2 / 2.46 | 11278.5 | 138245.4 / 0.327 | 104.6 | 71934.3 (0.586) | 19.8 |
| `concord_tun_system_direct` | 23.1 | 18.68 | 47.78 | 53.456 | 158.0 | 123226.1 / 3.57 | 20780.6 | 137971.3 / 0.397 | 105.0 | 68766.2 (0.676) | 25.09 |
| `honk_vless_tls` | 97.1 | 47.38 | 61.49 | 31.1 | 137.2 | 89336.9 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 160.2 | 66.46 | 106.57 | 18.032 | 124.5 | 76921.1 / 4.07 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 121.8 | 62.55 | 104.52 | 16.95 | 123.8 | 72465.4 / 4.27 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.5 | 20.78 | 26.11 | 17.317 | 179.2 | 87067.0 / 3.15 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 23.8 | 22.38 | 59.57 | 12.999 | 193.6 | 80495.1 / 3.23 | - | - | - | - | - |
| `honk_vless_vision` | 94.4 | 48.56 | 61.27 | 27.097 | 136.9 | 88082.5 / 3.36 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 134.7 | 66.0 | 109.68 | 17.286 | 136.1 | 77205.8 / 4.04 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 148.6 | 63.8 | 103.69 | 16.321 | 134.2 | 72638.0 / 4.31 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.7 | 20.91 | 27.27 | 17.526 | 178.7 | 84542.7 / 3.24 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.3 | 22.27 | 59.75 | 13.251 | 194.2 | 78790.8 / 3.32 | - | - | - | - | - |
| `honk_ss_aead` | 92.1 | 44.77 | 58.75 | 29.995 | 137.1 | 85921.1 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 133.8 | 65.8 | 89.04 | 17.259 | 124.1 | 77957.6 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 133.2 | 62.07 | 80.45 | 17.351 | 121.7 | 74055.3 / 4.05 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.9 | 19.03 | 22.45 | 25.865 | 149.7 | 84482.0 / 3.32 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 24.0 | 20.76 | 58.17 | 17.006 | 183.0 | 77737.7 / 3.35 | - | - | - | - | - |
| `honk_ss_2022` | 82.4 | 44.97 | 67.95 | 29.91 | 134.1 | 84187.4 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 147.9 | 65.57 | 91.79 | 17.737 | 124.2 | 75602.3 / 3.98 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 133.5 | 63.04 | 81.34 | 16.396 | 124.1 | 67014.0 / 4.52 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 27.1 | 19.17 | 23.3 | 21.998 | 136.0 | 83234.1 / 3.4 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.6 | 20.73 | 58.15 | 16.622 | 184.5 | 77284.2 / 3.38 | - | - | - | - | - |
| `honk_snell_v6` | 87.7 | 43.56 | 61.75 | 20.281 | 146.6 | 63981.2 / 4.17 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 150.6 | 66.69 | 87.55 | 15.571 | 177.9 | 60042.3 / 5.07 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 131.4 | 62.83 | 77.96 | 15.512 | 178.5 | 57672.7 / 5.42 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 22.8 | 19.11 | 23.84 | 21.967 | 156.3 | 61490.6 / 4.53 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.4 | 20.52 | 57.89 | 14.967 | 182.2 | 57998.3 / 4.7 | - | - | - | - | - |
| `honk_hy2` | 82.9 | 47.65 | 84.88 | 6.522 | 118.0 | 78293.4 / 3.18 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 148.9 | 69.41 | 113.95 | 3.671 | 128.0 | 68814.1 / 3.75 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 147.2 | 65.82 | 101.06 | 3.676 | 129.3 | 66266.3 / 3.92 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.5 | 22.09 | 44.29 | 3.675 | 118.7 | 76961.7 / 3.3 | - | - | - | - | - |
| `concord_tun_system_hy2` | 24.3 | 23.19 | 79.45 | 2.947 | 130.0 | 67016.3 / 3.55 | - | - | - | - | - |
| `honk_trojan` | 93.8 | 47.2 | 62.14 | 28.832 | 137.2 | 86781.1 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 147.0 | 66.39 | 105.69 | 17.422 | 121.9 | 76360.5 / 4.09 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 136.1 | 63.0 | 103.12 | 17.398 | 125.8 | 73580.0 / 4.32 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.9 | 21.11 | 27.51 | 18.945 | 180.6 | 87734.4 / 3.19 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.7 | 22.12 | 60.12 | 13.658 | 194.3 | 80900.6 / 3.24 | - | - | - | - | - |
| `honk_vmess` | 84.0 | 46.16 | 60.11 | 19.952 | 143.7 | 82214.1 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 146.5 | 64.99 | 109.28 | 16.863 | 116.7 | 76439.6 / 3.98 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 120.7 | 62.32 | 96.42 | 16.122 | 117.5 | 72414.2 / 4.18 | - | - | - | - | - |
| `honk_anytls` | 87.6 | 48.72 | 69.01 | 21.314 | 138.1 | 86678.9 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 147.0 | 66.52 | 94.95 | 17.484 | 142.3 | 70632.7 / 4.3 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 137.8 | 63.11 | 86.19 | 16.957 | 142.2 | 65969.4 / 4.7 | - | - | - | - | - |
| `honk_tuic` | 86.7 | 46.95 | 82.97 | 5.145 | 113.9 | 78652.9 / 3.3 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 150.0 | 66.95 | 111.86 | 3.614 | 127.0 | 68037.7 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 134.8 | 65.47 | 98.07 | 3.55 | 128.4 | 65438.3 / 3.95 | - | - | - | - | - |
| `honk_naive` | 86.5 | 48.55 | 65.25 | 14.01 | 132.8 | 89187.2 / 2.68 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 88.4 | 47.71 | 57.48 | 14.699 | 158.8 | 86091.6 / 3.08 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 98.3 | 47.12 | 128.02 | 4.408 | 69.9 | 74561.0 / 3.77 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 133.51G / 189.9k / 56.0M | 72.10G / 124.0k / 116.3M | 66.77G / 113.8k / 88.2M | 66.96G / 124.2k / 19.8M | 53.46G / 123.2k / 47.8M |
| **VLESS+TLS** | 31.10G / 89.3k / 61.5M | 18.03G / 76.9k / 106.6M | 16.95G / 72.5k / 104.5M | 17.32G / 87.1k / 26.1M | 13.00G / 80.5k / 59.6M |
| **VLESS+Vision** | 27.10G / 88.1k / 61.3M | 17.29G / 77.2k / 109.7M | 16.32G / 72.6k / 103.7M | 17.53G / 84.5k / 27.3M | 13.25G / 78.8k / 59.8M |
| **SS AEAD** | 30.00G / 85.9k / 58.8M | 17.26G / 78.0k / 89.0M | 17.35G / 74.1k / 80.5M | 25.86G / 84.5k / 22.4M | 17.01G / 77.7k / 58.2M |
| **SS-2022** | 29.91G / 84.2k / 68.0M | 17.74G / 75.6k / 91.8M | 16.40G / 67.0k / 81.3M | 22.00G / 83.2k / 23.3M | 16.62G / 77.3k / 58.1M |
| **Snell v6** | 20.28G / 64.0k / 61.8M | 15.57G / 60.0k / 87.5M | 15.51G / 57.7k / 78.0M | 21.97G / 61.5k / 23.8M | 14.97G / 58.0k / 57.9M |
| **Hysteria2** | 6.52G / 78.3k / 84.9M | 3.67G / 68.8k / 114.0M | 3.68G / 66.3k / 101.1M | 3.67G / 77.0k / 44.3M | 2.95G / 67.0k / 79.5M |
| **Trojan+TLS** | 28.83G / 86.8k / 62.1M | 17.42G / 76.4k / 105.7M | 17.40G / 73.6k / 103.1M | 18.95G / 87.7k / 27.5M | 13.66G / 80.9k / 60.1M |
| **VMess** | 19.95G / 82.2k / 60.1M | 16.86G / 76.4k / 109.3M | 16.12G / 72.4k / 96.4M | - | - |
| **AnyTLS** | 21.31G / 86.7k / 69.0M | 17.48G / 70.6k / 95.0M | 16.96G / 66.0k / 86.2M | - | - |
| **TUIC** | 5.14G / 78.7k / 83.0M | 3.61G / 68.0k / 111.9M | 3.55G / 65.4k / 98.1M | - | - |
| **Naive** | 14.01G / 89.2k / 65.2M | - | - | - | - |
| **TrustTunnel H2** | 14.70G / 86.1k / 57.5M | - | - | - | - |
| **TrustTunnel H3** | 4.41G / 74.6k / 128.0M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +85.2% (honk better) | +53.1% (honk better) | -51.8% (honk better) |
| Direct (honk eBPF vs honk TUN) | +161.0% (honk better) | +51.0% (honk better) | -30.6% (honk better) |
| Direct (honk TProxy vs concord TProxy) | -8.7% (concord better) | +5.0% (honk better) | +150.7% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -23.4% (sing-box better) | +10.5% (honk better) | -8.5% (honk better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | -7.4% (sing-box better) | +9.2% (honk better) | -46.5% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +167.1% (honk better) | +67.6% (honk better) | -65.8% (honk better) |
| Direct (honk TUN vs concord TUN system) | -4.3% (concord better) | +2.1% (honk better) | +68.9% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +100.0% (honk better) | +66.8% (honk better) | -36.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +72.5% (honk better) | +16.1% (honk better) | -42.3% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +83.5% (honk better) | +23.3% (honk better) | -41.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +56.8% (honk better) | +14.1% (honk better) | -44.1% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +66.0% (honk better) | +21.3% (honk better) | -40.9% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +73.8% (honk better) | +10.2% (honk better) | -34.0% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +72.9% (honk better) | +16.0% (honk better) | -27.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +68.6% (honk better) | +11.4% (honk better) | -26.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +82.4% (honk better) | +25.6% (honk better) | -16.5% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +30.2% (honk better) | +6.6% (honk better) | -29.5% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +30.7% (honk better) | +10.9% (honk better) | -20.8% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +77.7% (honk better) | +13.8% (honk better) | -25.5% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +77.4% (honk better) | +18.1% (honk better) | -16.0% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +99.4% (honk better) | +52.8% (honk better) | +182.9% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +149.8% (honk better) | +54.1% (honk better) | +17.2% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +79.6% (honk better) | +2.6% (honk better) | +135.5% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +139.2% (honk better) | +11.0% (honk better) | +3.2% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +54.6% (honk better) | +4.2% (honk better) | +124.7% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +104.5% (honk better) | +11.8% (honk better) | +2.5% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +16.0% (honk better) | +1.7% (honk better) | +161.7% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +76.4% (honk better) | +10.5% (honk better) | +1.0% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | +36.0% (honk better) | +1.1% (honk better) | +191.6% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +79.9% (honk better) | +8.9% (honk better) | +16.9% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | -7.7% (concord better) | +4.1% (honk better) | +159.0% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +35.5% (honk better) | +10.3% (honk better) | +6.7% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +77.5% (honk better) | +1.7% (honk better) | +91.6% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +121.3% (honk better) | +16.8% (honk better) | +6.8% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 167
  bar [133.515, 51.162, 61.813, 61.128, 72.097, 66.765, 19.156, 66.958, 53.456, 31.1, 18.032, 16.95, 17.317, 12.999, 27.097, 17.286, 16.321, 17.526, 13.251, 29.995, 17.259, 17.351, 25.865, 17.006, 29.91, 17.737, 16.396, 21.998, 16.622, 20.281, 15.571, 15.512, 21.967, 14.967, 6.522, 3.671, 3.676, 3.675, 2.947, 28.832, 17.422, 17.398, 18.945, 13.658, 19.952, 16.863, 16.122, 21.314, 17.484, 16.957, 5.145, 3.614, 3.55, 14.01, 14.699, 4.408]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 295
  bar [56.02, 80.68, 47.21, 49.63, 116.32, 88.18, 236.13, 19.8, 47.78, 61.49, 106.57, 104.52, 26.11, 59.57, 61.27, 109.68, 103.69, 27.27, 59.75, 58.75, 89.04, 80.45, 22.45, 58.17, 67.95, 91.79, 81.34, 23.3, 58.15, 61.75, 87.55, 77.96, 23.84, 57.89, 84.88, 113.95, 101.06, 44.29, 79.45, 62.14, 105.69, 103.12, 27.51, 60.12, 60.11, 109.28, 96.42, 69.01, 94.95, 86.19, 82.97, 111.86, 98.07, 65.25, 57.48, 128.02]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 227855
  bar [189879.8, 125770.8, 124350.4, 130411.0, 124039.6, 113836.4, 75046.2, 124236.2, 123226.1, 89336.9, 76921.1, 72465.4, 87067.0, 80495.1, 88082.5, 77205.8, 72638.0, 84542.7, 78790.8, 85921.1, 77957.6, 74055.3, 84482.0, 77737.7, 84187.4, 75602.3, 67014.0, 83234.1, 77284.2, 63981.2, 60042.3, 57672.7, 61490.6, 57998.3, 78293.4, 68814.1, 66266.3, 76961.7, 67016.3, 86781.1, 76360.5, 73580.0, 87734.4, 80900.6, 82214.1, 76439.6, 72414.2, 86678.9, 70632.7, 65969.4, 78652.9, 68037.7, 65438.3, 89187.2, 86091.6, 74561.0]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 50599 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2553 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10, `ns_proxy.Tcp.RetransSegs` 6 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1381, `ns_proxy.Tcp.RetransSegs` 37476, `ns_upstream.TcpExt.PruneCalled` 2 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 233, `ns_proxy.Tcp.RetransSegs` 29 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 872, `ns_proxy.Tcp.RetransSegs` 23086, `ns_upstream.TcpExt.PruneCalled` 8 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 803, `ns_proxy.Tcp.RetransSegs` 32 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 43522, `ns_proxy.Tcp.RetransSegs` 1339 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 585 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 895, `ns_proxy.Tcp.RetransSegs` 16861, `ns_upstream.TcpExt.PruneCalled` 13 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 596 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3535 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 837 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 59446, `ns_proxy.Tcp.RetransSegs` 35528, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 632, `ns_proxy.Tcp.RetransSegs` 5 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6263, `ns_proxy.Tcp.RetransSegs` 1124, `ns_upstream.Tcp.RetransSegs` 52 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 280 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7181, `ns_proxy.Tcp.RetransSegs` 3003, `ns_upstream.Tcp.RetransSegs` 6439, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 429 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2856, `ns_proxy.Tcp.RetransSegs` 2208, `ns_upstream.Tcp.RetransSegs` 5411 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3814, `ns_proxy.Tcp.RetransSegs` 213, `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 765 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2400, `ns_proxy.Tcp.RetransSegs` 81, `ns_upstream.Tcp.RetransSegs` 47 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5367, `ns_proxy.Tcp.RetransSegs` 929, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 410 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7314, `ns_proxy.Tcp.RetransSegs` 1219, `ns_upstream.Tcp.RetransSegs` 5981 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 283 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2571, `ns_proxy.Tcp.RetransSegs` 1719, `ns_upstream.Tcp.RetransSegs` 3572 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2618, `ns_proxy.Tcp.RetransSegs` 181, `ns_upstream.Tcp.RetransSegs` 47 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 88 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4247, `ns_proxy.Tcp.RetransSegs` 82, `ns_upstream.Tcp.RetransSegs` 19 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5774, `ns_proxy.Tcp.RetransSegs` 1761, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 99 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3321, `ns_proxy.Tcp.RetransSegs` 1115, `ns_upstream.Tcp.RetransSegs` 4810 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 312 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1946, `ns_proxy.Tcp.RetransSegs` 1041, `ns_upstream.Tcp.RetransSegs` 5032, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4951, `ns_proxy.Tcp.RetransSegs` 705, `ns_upstream.Tcp.RetransSegs` 57 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 55 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7749, `ns_proxy.Tcp.RetransSegs` 59, `ns_upstream.Tcp.RetransSegs` 39 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 16 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5849, `ns_proxy.Tcp.RetransSegs` 691, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 126 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7059, `ns_proxy.Tcp.RetransSegs` 987, `ns_upstream.Tcp.RetransSegs` 3093 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 171 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3519, `ns_proxy.Tcp.RetransSegs` 1322, `ns_upstream.Tcp.RetransSegs` 2822 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5798, `ns_proxy.Tcp.RetransSegs` 1079, `ns_upstream.Tcp.RetransSegs` 64 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6888, `ns_proxy.Tcp.RetransSegs` 96, `ns_upstream.Tcp.RetransSegs` 46 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4842, `ns_proxy.Tcp.RetransSegs` 847, `ns_upstream.Tcp.RetransSegs` 30 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5717, `ns_proxy.Tcp.RetransSegs` 272, `ns_upstream.Tcp.RetransSegs` 39 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3366, `ns_proxy.Tcp.RetransSegs` 240, `ns_upstream.Tcp.RetransSegs` 32 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5799, `ns_proxy.Tcp.RetransSegs` 710, `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3347, `ns_proxy.Tcp.RetransSegs` 124, `ns_upstream.Tcp.RetransSegs` 54 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 301, `ns_upstream.Tcp.RetransSegs` 13 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3920 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 420, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1795 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 138, `ns_upstream.Tcp.RetransSegs` 7 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5598, `ns_proxy.Tcp.RetransSegs` 1059, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 329 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7266, `ns_proxy.Tcp.RetransSegs` 1832, `ns_upstream.Tcp.RetransSegs` 6142 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 160 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2669, `ns_proxy.Tcp.RetransSegs` 1494, `ns_upstream.Tcp.RetransSegs` 5354, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3599, `ns_proxy.Tcp.RetransSegs` 173, `ns_upstream.Tcp.RetransSegs` 18 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3570, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 88 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 443 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2892, `ns_proxy.Tcp.RetransSegs` 396, `ns_upstream.Tcp.RetransSegs` 1009, `ns_upstream.TcpExt.PruneCalled` 12 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 468 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7255, `ns_proxy.Tcp.RetransSegs` 1041, `ns_upstream.Tcp.RetransSegs` 7311, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 364 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2626, `ns_proxy.Tcp.RetransSegs` 995, `ns_upstream.Tcp.RetransSegs` 4667, `ns_upstream.TcpExt.PruneCalled` 13 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 13 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4710, `ns_proxy.Tcp.RetransSegs` 758, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 48, `ns_upstream.Tcp.RetransSegs` 47 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7381, `ns_proxy.Tcp.RetransSegs` 2258, `ns_upstream.Tcp.RetransSegs` 420 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 45 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2606, `ns_proxy.Tcp.RetransSegs` 2549, `ns_upstream.Tcp.RetransSegs` 558 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 538, `ns_upstream.Tcp.RetransSegs` 297 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3525, `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `honk_naive` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 34 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6, `ns_upstream.Tcp.RetransSegs` 12 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 314, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 766 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4220, `ns_upstream.Tcp.RetransSegs` 45 |
