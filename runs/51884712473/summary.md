# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.11 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 93.3 | 43.62 | 49.69 | 132.787 | 0.1 | 188632.3 / 2.68 | 30929.8 | 372909.1 / 0.119 | 0.2 | 87446.5 (0.829) | 44.5 |
| `honk_tun_direct` | 36.7 | 42.75 | 94.89 | 54.064 | 157.4 | 124775.6 / 3.24 | 29493.0 | 141699.1 / 0.374 | 104.8 | 68822.2 (0.95) | 69.46 |
| `honk_tun_redirect_direct` | 65.1 | 43.46 | 48.8 | 64.526 | 78.1 | 124356.6 / 2.43 | 21174.8 | 138466.2 / 0.398 | 103.8 | 79127.1 (0.488) | 48.79 |
| `honk_tproxy_direct` | 28.4 | 40.26 | 51.54 | 64.923 | 76.4 | 129829.0 / 2.33 | 22017.7 | 139270.1 / 0.32 | 88.4 | 73346.7 (0.652) | 51.21 |
| `singbox_ebpf_socket_assign_direct` | 150.2 | 65.5 | 115.9 | 66.928 | 81.6 | 119735.4 / 2.9 | 7653.7 | 77314.2 / 0.924 | 157.5 | 37130.9 (1.087) | 107.52 |
| `singbox_tun_go_direct` | 191.8 | 62.9 | 86.2 | 64.163 | 84.6 | 111122.4 / 3.04 | 6327.1 | 91625.1 / 0.369 | 56.8 | 34811.0 (0.879) | 86.2 |
| `singbox_tun_go_pure_direct` | 53.6 | 61.55 | 235.13 | 19.303 | 101.3 | 73862.2 / 2.53 | 8826.3 | 106420.2 / 0.281 | 56.2 | 66178.5 (0.818) | 88.95 |
| `concord_tproxy_direct` | 23.9 | 17.61 | 19.41 | 62.631 | 79.3 | 120985.5 / 2.52 | 11402.9 | 136216.5 / 0.322 | 105.1 | 70670.3 (0.601) | 19.41 |
| `concord_tun_system_direct` | 24.1 | 18.87 | 47.72 | 54.563 | 158.6 | 120617.4 / 3.49 | 20005.9 | 135053.8 / 0.397 | 105.2 | 66126.4 (0.684) | 24.14 |
| `honk_vless_tls` | 90.1 | 48.18 | 64.48 | 30.323 | 135.0 | 88953.9 / 3.31 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 135.6 | 66.44 | 106.64 | 18.807 | 123.2 | 79243.5 / 3.92 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 119.8 | 63.07 | 101.05 | 18.107 | 124.1 | 74599.3 / 4.08 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.6 | 21.07 | 26.96 | 18.288 | 180.3 | 87866.6 / 3.16 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 23.9 | 22.28 | 59.81 | 14.21 | 195.2 | 81070.9 / 3.21 | - | - | - | - | - |
| `honk_vless_vision` | 82.8 | 50.0 | 64.02 | 28.064 | 137.0 | 87637.7 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 134.6 | 66.13 | 110.81 | 17.949 | 135.1 | 77405.8 / 3.99 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 133.9 | 62.12 | 101.14 | 17.129 | 136.8 | 73441.7 / 4.21 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.5 | 20.92 | 27.16 | 18.875 | 182.0 | 85469.4 / 3.25 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.4 | 22.2 | 60.34 | 13.339 | 194.6 | 78591.6 / 3.32 | - | - | - | - | - |
| `honk_ss_aead` | 85.8 | 46.08 | 61.05 | 30.006 | 137.6 | 84871.5 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 148.1 | 65.39 | 89.91 | 17.878 | 125.2 | 78278.6 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 119.4 | 62.05 | 79.19 | 18.066 | 123.1 | 74810.3 / 4.0 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.4 | 19.01 | 22.2 | 29.565 | 151.1 | 86636.6 / 3.32 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.1 | 20.42 | 58.32 | 19.765 | 183.8 | 80038.9 / 3.21 | - | - | - | - | - |
| `honk_ss_2022` | 98.0 | 46.8 | 70.08 | 32.977 | 135.4 | 86520.2 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 133.0 | 66.32 | 89.37 | 20.837 | 124.8 | 78542.1 / 3.75 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 132.4 | 62.45 | 80.14 | 19.619 | 125.3 | 74336.3 / 4.06 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.8 | 19.37 | 23.33 | 32.352 | 139.5 | 86476.2 / 3.29 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 22.7 | 20.69 | 58.24 | 18.804 | 183.5 | 79909.8 / 3.26 | - | - | - | - | - |
| `honk_snell_v6` | 84.4 | 46.23 | 56.83 | 22.829 | 148.6 | 65143.2 / 4.07 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 147.8 | 65.92 | 86.16 | 15.769 | 178.4 | 60004.4 / 5.2 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 133.2 | 62.85 | 77.64 | 15.578 | 178.5 | 57544.8 / 5.39 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 22.8 | 19.4 | 23.71 | 21.743 | 155.9 | 61437.3 / 4.51 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.3 | 20.45 | 58.0 | 14.722 | 181.5 | 57719.2 / 4.71 | - | - | - | - | - |
| `honk_hy2` | 88.3 | 48.17 | 84.31 | 6.376 | 118.8 | 77671.6 / 3.16 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 149.6 | 68.04 | 114.8 | 3.701 | 127.5 | 69593.0 / 3.67 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 134.5 | 65.54 | 104.73 | 3.657 | 127.1 | 66943.7 / 3.8 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.0 | 22.18 | 44.35 | 3.721 | 119.1 | 76694.1 / 3.18 | - | - | - | - | - |
| `concord_tun_system_hy2` | 24.2 | 23.23 | 79.48 | 3.315 | 129.6 | 68831.1 / 3.42 | - | - | - | - | - |
| `honk_trojan` | 80.8 | 48.33 | 60.77 | 31.959 | 136.2 | 89249.8 / 3.25 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 147.5 | 66.42 | 106.5 | 19.264 | 124.3 | 79685.0 / 3.9 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 119.3 | 62.94 | 100.53 | 19.419 | 127.1 | 75643.8 / 4.06 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.1 | 20.93 | 27.07 | 18.916 | 181.8 | 86296.7 / 3.21 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.4 | 22.45 | 59.82 | 13.641 | 194.7 | 80768.7 / 3.25 | - | - | - | - | - |
| `honk_vmess` | 84.5 | 47.41 | 64.36 | 20.892 | 142.4 | 82179.6 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 133.3 | 66.16 | 103.86 | 16.925 | 117.4 | 75688.9 / 3.94 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 132.4 | 61.88 | 94.61 | 16.647 | 119.7 | 72559.9 / 4.16 | - | - | - | - | - |
| `honk_anytls` | 87.1 | 49.14 | 72.53 | 21.289 | 137.1 | 87071.2 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 147.2 | 66.61 | 95.12 | 19.434 | 143.1 | 72910.0 / 4.2 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 132.5 | 61.96 | 84.48 | 18.107 | 145.1 | 68309.9 / 4.49 | - | - | - | - | - |
| `honk_tuic` | 83.0 | 47.95 | 86.2 | 5.267 | 107.5 | 79235.7 / 3.12 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 134.6 | 67.46 | 113.53 | 3.548 | 126.1 | 68213.1 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 133.3 | 64.6 | 97.84 | 3.515 | 127.7 | 65877.6 / 3.92 | - | - | - | - | - |
| `honk_naive` | 88.4 | 48.61 | 63.67 | 13.838 | 132.9 | 88240.6 / 2.72 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 87.3 | 48.32 | 57.74 | 14.538 | 156.2 | 85891.5 / 3.09 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 85.2 | 45.16 | 131.36 | 4.503 | 71.2 | 74635.5 / 3.57 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 132.79G / 188.6k / 49.7M | 66.93G / 119.7k / 115.9M | 64.16G / 111.1k / 86.2M | 62.63G / 121.0k / 19.4M | 54.56G / 120.6k / 47.7M |
| **VLESS+TLS** | 30.32G / 89.0k / 64.5M | 18.81G / 79.2k / 106.6M | 18.11G / 74.6k / 101.0M | 18.29G / 87.9k / 27.0M | 14.21G / 81.1k / 59.8M |
| **VLESS+Vision** | 28.06G / 87.6k / 64.0M | 17.95G / 77.4k / 110.8M | 17.13G / 73.4k / 101.1M | 18.88G / 85.5k / 27.2M | 13.34G / 78.6k / 60.3M |
| **SS AEAD** | 30.01G / 84.9k / 61.0M | 17.88G / 78.3k / 89.9M | 18.07G / 74.8k / 79.2M | 29.57G / 86.6k / 22.2M | 19.77G / 80.0k / 58.3M |
| **SS-2022** | 32.98G / 86.5k / 70.1M | 20.84G / 78.5k / 89.4M | 19.62G / 74.3k / 80.1M | 32.35G / 86.5k / 23.3M | 18.80G / 79.9k / 58.2M |
| **Snell v6** | 22.83G / 65.1k / 56.8M | 15.77G / 60.0k / 86.2M | 15.58G / 57.5k / 77.6M | 21.74G / 61.4k / 23.7M | 14.72G / 57.7k / 58.0M |
| **Hysteria2** | 6.38G / 77.7k / 84.3M | 3.70G / 69.6k / 114.8M | 3.66G / 66.9k / 104.7M | 3.72G / 76.7k / 44.4M | 3.31G / 68.8k / 79.5M |
| **Trojan+TLS** | 31.96G / 89.2k / 60.8M | 19.26G / 79.7k / 106.5M | 19.42G / 75.6k / 100.5M | 18.92G / 86.3k / 27.1M | 13.64G / 80.8k / 59.8M |
| **VMess** | 20.89G / 82.2k / 64.4M | 16.93G / 75.7k / 103.9M | 16.65G / 72.6k / 94.6M | - | - |
| **AnyTLS** | 21.29G / 87.1k / 72.5M | 19.43G / 72.9k / 95.1M | 18.11G / 68.3k / 84.5M | - | - |
| **TUIC** | 5.27G / 79.2k / 86.2M | 3.55G / 68.2k / 113.5M | 3.52G / 65.9k / 97.8M | - | - |
| **Naive** | 13.84G / 88.2k / 63.7M | - | - | - | - |
| **TrustTunnel H2** | 14.54G / 85.9k / 57.7M | - | - | - | - |
| **TrustTunnel H3** | 4.50G / 74.6k / 131.4M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +98.4% (honk better) | +57.5% (honk better) | -57.1% (honk better) |
| Direct (honk eBPF vs honk TUN) | +145.6% (honk better) | +51.2% (honk better) | -47.6% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +3.7% (honk better) | +7.3% (honk better) | +165.5% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -15.7% (sing-box better) | +12.3% (honk better) | +10.1% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +0.6% (honk better) | +11.9% (honk better) | -43.4% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +180.1% (honk better) | +68.9% (honk better) | -59.6% (honk better) |
| Direct (honk TUN vs concord TUN system) | -0.9% (concord better) | +3.4% (honk better) | +98.8% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +107.0% (honk better) | +69.8% (honk better) | -42.4% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +61.2% (honk better) | +12.3% (honk better) | -39.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +67.5% (honk better) | +19.2% (honk better) | -36.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +56.4% (honk better) | +13.2% (honk better) | -42.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +63.8% (honk better) | +19.3% (honk better) | -36.7% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +67.8% (honk better) | +8.4% (honk better) | -32.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +66.1% (honk better) | +13.4% (honk better) | -22.9% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +58.3% (honk better) | +10.2% (honk better) | -21.6% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +68.1% (honk better) | +16.4% (honk better) | -12.6% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +44.8% (honk better) | +8.6% (honk better) | -34.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +46.5% (honk better) | +13.2% (honk better) | -26.8% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +72.3% (honk better) | +11.6% (honk better) | -26.6% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +74.4% (honk better) | +16.0% (honk better) | -19.5% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +112.0% (honk better) | +55.9% (honk better) | +156.0% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +143.4% (honk better) | +56.4% (honk better) | +4.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +65.8% (honk better) | +1.2% (honk better) | +139.2% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +113.4% (honk better) | +9.7% (honk better) | +7.8% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +48.7% (honk better) | +2.5% (honk better) | +135.7% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +110.4% (honk better) | +11.5% (honk better) | +6.1% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +1.5% (honk better) | -2.0% (concord better) | +175.0% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +51.8% (honk better) | +6.0% (honk better) | +4.7% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | +1.9% (honk better) | +0.1% (honk better) | +200.4% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +75.4% (honk better) | +8.3% (honk better) | +20.3% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +5.0% (honk better) | +6.0% (honk better) | +139.7% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +55.1% (honk better) | +12.9% (honk better) | -2.0% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +71.4% (honk better) | +1.3% (honk better) | +90.1% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +92.3% (honk better) | +12.8% (honk better) | +6.1% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 166
  bar [132.787, 54.064, 64.526, 64.923, 66.928, 64.163, 19.303, 62.631, 54.563, 30.323, 18.807, 18.107, 18.288, 14.21, 28.064, 17.949, 17.129, 18.875, 13.339, 30.006, 17.878, 18.066, 29.565, 19.765, 32.977, 20.837, 19.619, 32.352, 18.804, 22.829, 15.769, 15.578, 21.743, 14.722, 6.376, 3.701, 3.657, 3.721, 3.315, 31.959, 19.264, 19.419, 18.916, 13.641, 20.892, 16.925, 16.647, 21.289, 19.434, 18.107, 5.267, 3.548, 3.515, 13.838, 14.538, 4.503]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 293
  bar [49.69, 94.89, 48.8, 51.54, 115.9, 86.2, 235.13, 19.41, 47.72, 64.48, 106.64, 101.05, 26.96, 59.81, 64.02, 110.81, 101.14, 27.16, 60.34, 61.05, 89.91, 79.19, 22.2, 58.32, 70.08, 89.37, 80.14, 23.33, 58.24, 56.83, 86.16, 77.64, 23.71, 58.0, 84.31, 114.8, 104.73, 44.35, 79.48, 60.77, 106.5, 100.53, 27.07, 59.82, 64.36, 103.86, 94.61, 72.53, 95.12, 84.48, 86.2, 113.53, 97.84, 63.67, 57.74, 131.36]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 226358
  bar [188632.3, 124775.6, 124356.6, 129829.0, 119735.4, 111122.4, 73862.2, 120985.5, 120617.4, 88953.9, 79243.5, 74599.3, 87866.6, 81070.9, 87637.7, 77405.8, 73441.7, 85469.4, 78591.6, 84871.5, 78278.6, 74810.3, 86636.6, 80038.9, 86520.2, 78542.1, 74336.3, 86476.2, 79909.8, 65143.2, 60004.4, 57544.8, 61437.3, 57719.2, 77671.6, 69593.0, 66943.7, 76694.1, 68831.1, 89249.8, 79685.0, 75643.8, 86296.7, 80768.7, 82179.6, 75688.9, 72559.9, 87071.2, 72910.0, 68309.9, 79235.7, 68213.1, 65877.6, 88240.6, 85891.5, 74635.5]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 823 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 42 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 872, `ns_proxy.Tcp.RetransSegs` 443 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1130, `ns_proxy.Tcp.RetransSegs` 28140, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 93, `ns_proxy.Tcp.RetransSegs` 132 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16348, `ns_proxy.Tcp.RetransSegs` 21000, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 415 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1151, `ns_proxy.Tcp.RetransSegs` 6347 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 133 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 877, `ns_proxy.Tcp.RetransSegs` 19909, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 11001 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1709 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8290, `ns_proxy.Tcp.RetransSegs` 16193, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1068 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 130, `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5840, `ns_proxy.Tcp.RetransSegs` 663, `ns_upstream.Tcp.RetransSegs` 19 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 406 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6146, `ns_proxy.Tcp.RetransSegs` 1465, `ns_upstream.Tcp.RetransSegs` 6563 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 468 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3372, `ns_proxy.Tcp.RetransSegs` 1088, `ns_upstream.Tcp.RetransSegs` 4635 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3249, `ns_proxy.Tcp.RetransSegs` 183, `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4103, `ns_proxy.Tcp.RetransSegs` 71, `ns_upstream.Tcp.RetransSegs` 46 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5569, `ns_proxy.Tcp.RetransSegs` 1310, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 40, `ns_upstream.Tcp.RetransSegs` 340 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6984, `ns_proxy.Tcp.RetransSegs` 3651, `ns_upstream.Tcp.RetransSegs` 4514, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 326 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2798, `ns_proxy.Tcp.RetransSegs` 1869, `ns_upstream.Tcp.RetransSegs` 5232 |
| `concord_tproxy_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4495, `ns_proxy.Tcp.RetransSegs` 171, `ns_upstream.Tcp.RetransSegs` 30 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 225 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3043, `ns_proxy.Tcp.RetransSegs` 57, `ns_upstream.Tcp.RetransSegs` 78 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 25 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5678, `ns_proxy.Tcp.RetransSegs` 1535, `ns_upstream.Tcp.RetransSegs` 44 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 193 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3347, `ns_proxy.Tcp.RetransSegs` 1947, `ns_upstream.Tcp.RetransSegs` 6518 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 349 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1855, `ns_proxy.Tcp.RetransSegs` 1418, `ns_upstream.Tcp.RetransSegs` 6480, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 29 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4634, `ns_proxy.Tcp.RetransSegs` 691, `ns_upstream.Tcp.RetransSegs` 108 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 716, `ns_upstream.Tcp.RetransSegs` 60 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5684, `ns_proxy.Tcp.RetransSegs` 54, `ns_upstream.Tcp.RetransSegs` 15 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 53 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6189, `ns_proxy.Tcp.RetransSegs` 1238, `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 35, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7329, `ns_proxy.Tcp.RetransSegs` 2181, `ns_upstream.Tcp.RetransSegs` 4447 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 236 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3353, `ns_proxy.Tcp.RetransSegs` 2177, `ns_upstream.Tcp.RetransSegs` 2870, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 41 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6655, `ns_proxy.Tcp.RetransSegs` 1353, `ns_upstream.Tcp.RetransSegs` 57 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6993, `ns_proxy.Tcp.RetransSegs` 99, `ns_upstream.Tcp.RetransSegs` 63 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 26 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4866, `ns_proxy.Tcp.RetransSegs` 992, `ns_upstream.Tcp.RetransSegs` 7 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 7 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6262, `ns_proxy.Tcp.RetransSegs` 354, `ns_upstream.Tcp.RetransSegs` 94 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3801, `ns_proxy.Tcp.RetransSegs` 226, `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5615, `ns_proxy.Tcp.RetransSegs` 816, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5643, `ns_proxy.Tcp.RetransSegs` 145, `ns_upstream.Tcp.RetransSegs` 33 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 229, `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4003 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 58 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 536, `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1778 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 151, `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5625, `ns_proxy.Tcp.RetransSegs` 1401, `ns_upstream.Tcp.RetransSegs` 42 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 596 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7740, `ns_proxy.Tcp.RetransSegs` 1505, `ns_upstream.Tcp.RetransSegs` 7621, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 606 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3677, `ns_proxy.Tcp.RetransSegs` 1925, `ns_upstream.Tcp.RetransSegs` 7220, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4674, `ns_proxy.Tcp.RetransSegs` 143, `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3803, `ns_proxy.Tcp.RetransSegs` 70, `ns_upstream.Tcp.RetransSegs` 23 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1234 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3234, `ns_proxy.Tcp.RetransSegs` 530, `ns_upstream.Tcp.RetransSegs` 761 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 321 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7900, `ns_proxy.Tcp.RetransSegs` 1605, `ns_upstream.Tcp.RetransSegs` 7780, `ns_upstream.TcpExt.PruneCalled` 22 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 437 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2928, `ns_proxy.Tcp.RetransSegs` 1311, `ns_upstream.Tcp.RetransSegs` 7092, `ns_upstream.TcpExt.PruneCalled` 7 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5053, `ns_proxy.Tcp.RetransSegs` 1767, `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 66 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7608, `ns_proxy.Tcp.RetransSegs` 1187, `ns_upstream.Tcp.RetransSegs` 579 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 29 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2531, `ns_proxy.Tcp.RetransSegs` 1719, `ns_upstream.Tcp.RetransSegs` 414 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 109, `ns_upstream.Tcp.RetransSegs` 149 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3745 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 26 |
| `singbox_tun_go_tuic` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 88 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 291, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 9 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 646 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4395, `ns_upstream.Tcp.RetransSegs` 64 |
