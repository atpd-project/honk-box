# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.51 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 89.5 | 50.66 | 51.1 | 134.271 | 0.1 | 187904.4 / 2.76 | 31055.2 | 394437.7 / 0.098 | 0.2 | 85253.2 (0.803) | 37.84 |
| `honk_tun_direct` | 36.8 | 36.0 | 105.18 | 34.278 | 210.3 | 120786.9 / 2.7 | 30777.4 | 144922.5 / 0.359 | 105.7 | 68950.0 (0.974) | 55.03 |
| `honk_tun_redirect_direct` | 64.4 | 33.96 | 37.66 | 65.75 | 75.5 | 125748.2 / 2.4 | 20590.3 | 135676.3 / 0.433 | 96.8 | 78225.4 (0.5) | 37.66 |
| `honk_tproxy_direct` | 40.2 | 32.05 | 43.55 | 61.744 | 74.1 | 128476.3 / 2.33 | 20763.0 | 137276.5 / 0.333 | 89.1 | 72110.8 (0.645) | 43.55 |
| `singbox_ebpf_socket_assign_direct` | 140.6 | 64.52 | 114.39 | 61.485 | 79.3 | 119316.6 / 2.88 | 8208.4 | 76328.5 / 0.934 | 161.1 | 36208.8 (1.077) | 110.52 |
| `singbox_tun_go_direct` | 171.0 | 61.43 | 85.26 | 58.018 | 81.8 | 106048.6 / 3.23 | 6071.0 | 90006.4 / 0.372 | 57.1 | 35154.1 (0.868) | 85.26 |
| `singbox_tun_go_pure_direct` | 51.3 | 61.24 | 234.17 | 19.231 | 101.3 | 75594.4 / 2.5 | 8689.8 | 108264.3 / 0.639 | 56.1 | 68125.4 (0.852) | 88.22 |
| `concord_tproxy_direct` | 22.7 | 17.54 | 26.87 | 62.037 | 77.8 | 122180.2 / 2.49 | 11670.6 | 138306.8 / 0.31 | 106.4 | 70645.6 (0.625) | 18.97 |
| `concord_tun_system_direct` | 24.5 | 18.89 | 47.95 | 52.994 | 157.2 | 120911.0 / 3.45 | 20081.1 | 137327.4 / 0.384 | 106.9 | 68350.8 (0.664) | 24.92 |
| `honk_vless_tls` | 87.4 | 53.92 | 54.38 | 28.187 | 136.9 | 86259.1 / 3.41 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 136.8 | 66.27 | 112.23 | 18.292 | 123.9 | 79157.9 / 3.98 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 131.6 | 63.14 | 100.01 | 17.599 | 125.9 | 75006.8 / 4.15 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.6 | 20.79 | 26.66 | 17.189 | 178.9 | 87097.5 / 3.29 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.6 | 22.13 | 59.43 | 13.381 | 194.8 | 80647.2 / 3.24 | - | - | - | - | - |
| `honk_vless_vision` | 89.9 | 51.49 | 58.59 | 24.417 | 151.5 | 82564.6 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 148.6 | 66.11 | 112.92 | 16.468 | 136.3 | 76609.9 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 152.9 | 63.72 | 102.95 | 15.977 | 139.1 | 72248.0 / 4.29 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 25.1 | 21.0 | 27.55 | 16.835 | 179.2 | 84476.9 / 3.33 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.7 | 22.24 | 60.12 | 13.011 | 193.6 | 78319.7 / 3.39 | - | - | - | - | - |
| `honk_ss_aead` | 99.2 | 53.2 | 56.04 | 27.192 | 136.6 | 82492.9 / 3.3 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 149.2 | 65.38 | 88.36 | 16.585 | 124.8 | 77618.0 / 3.89 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 141.1 | 63.01 | 80.48 | 16.52 | 123.6 | 73395.7 / 4.11 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.3 | 19.19 | 22.68 | 26.485 | 149.8 | 84620.8 / 3.3 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.7 | 20.57 | 58.38 | 17.326 | 182.8 | 78174.1 / 3.32 | - | - | - | - | - |
| `honk_ss_2022` | 85.8 | 50.63 | 51.24 | 29.589 | 135.5 | 84121.6 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 147.6 | 66.23 | 91.11 | 20.165 | 125.8 | 78752.1 / 3.8 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 147.8 | 62.63 | 80.23 | 20.4 | 125.2 | 75382.6 / 3.98 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.3 | 19.4 | 23.57 | 33.152 | 139.4 | 86485.0 / 3.27 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.2 | 20.7 | 58.18 | 19.234 | 183.5 | 79785.5 / 3.29 | - | - | - | - | - |
| `honk_snell_v6` | 86.7 | 48.96 | 54.43 | 22.566 | 147.7 | 64580.3 / 4.11 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 147.5 | 65.98 | 86.91 | 15.694 | 178.6 | 59800.4 / 5.14 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 133.0 | 62.62 | 77.11 | 15.197 | 178.0 | 57579.4 / 5.3 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.0 | 19.16 | 23.48 | 21.17 | 155.5 | 61297.4 / 4.5 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.8 | 20.34 | 57.61 | 14.489 | 182.7 | 57700.1 / 4.71 | - | - | - | - | - |
| `honk_hy2` | 86.4 | 53.9 | 76.38 | 6.225 | 119.0 | 77859.7 / 3.18 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 150.0 | 68.46 | 113.97 | 3.55 | 127.5 | 68775.2 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 150.2 | 66.19 | 104.41 | 3.608 | 129.4 | 66251.4 / 3.95 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.2 | 21.65 | 43.68 | 3.388 | 119.4 | 77003.1 / 3.18 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.9 | 23.3 | 79.42 | 3.083 | 130.7 | 69130.0 / 3.43 | - | - | - | - | - |
| `honk_trojan` | 87.7 | 60.3 | 60.63 | 29.531 | 137.3 | 87606.9 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 133.6 | 66.71 | 113.67 | 18.046 | 124.4 | 79625.1 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 132.2 | 62.93 | 100.41 | 18.76 | 126.7 | 75728.3 / 4.11 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.3 | 20.75 | 25.93 | 19.111 | 181.2 | 87834.7 / 3.19 | - | - | - | - | - |
| `concord_tun_system_trojan` | 23.7 | 22.12 | 59.46 | 13.462 | 194.5 | 80409.2 / 3.28 | - | - | - | - | - |
| `honk_vmess` | 85.4 | 46.98 | 55.81 | 19.958 | 137.5 | 80716.9 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 148.5 | 65.3 | 105.93 | 16.617 | 117.8 | 76184.8 / 3.96 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 132.6 | 61.45 | 96.24 | 16.034 | 119.8 | 73363.4 / 4.12 | - | - | - | - | - |
| `honk_anytls` | 84.9 | 60.32 | 62.58 | 21.445 | 139.1 | 85711.8 / 2.97 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 134.2 | 65.56 | 94.86 | 19.026 | 142.8 | 73947.9 / 4.15 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 133.0 | 62.4 | 86.2 | 19.051 | 147.3 | 69565.5 / 4.49 | - | - | - | - | - |
| `honk_tuic` | 85.0 | 54.53 | 75.8 | 5.371 | 107.0 | 79628.7 / 3.11 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 151.5 | 67.73 | 110.58 | 3.614 | 126.8 | 69085.6 / 3.76 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 134.6 | 64.87 | 100.43 | 3.64 | 128.3 | 65811.8 / 3.94 | - | - | - | - | - |
| `honk_naive` | 91.6 | 54.36 | 57.63 | 13.659 | 135.0 | 86552.7 / 2.77 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 102.7 | 45.52 | 48.12 | 14.479 | 157.9 | 83358.2 / 3.21 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 90.0 | 54.0 | 126.87 | 4.487 | 72.2 | 74448.2 / 3.55 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 134.27G / 187.9k / 51.1M | 61.48G / 119.3k / 114.4M | 58.02G / 106.0k / 85.3M | 62.04G / 122.2k / 26.9M | 52.99G / 120.9k / 48.0M |
| **VLESS+TLS** | 28.19G / 86.3k / 54.4M | 18.29G / 79.2k / 112.2M | 17.60G / 75.0k / 100.0M | 17.19G / 87.1k / 26.7M | 13.38G / 80.6k / 59.4M |
| **VLESS+Vision** | 24.42G / 82.6k / 58.6M | 16.47G / 76.6k / 112.9M | 15.98G / 72.2k / 103.0M | 16.84G / 84.5k / 27.6M | 13.01G / 78.3k / 60.1M |
| **SS AEAD** | 27.19G / 82.5k / 56.0M | 16.59G / 77.6k / 88.4M | 16.52G / 73.4k / 80.5M | 26.48G / 84.6k / 22.7M | 17.33G / 78.2k / 58.4M |
| **SS-2022** | 29.59G / 84.1k / 51.2M | 20.16G / 78.8k / 91.1M | 20.40G / 75.4k / 80.2M | 33.15G / 86.5k / 23.6M | 19.23G / 79.8k / 58.2M |
| **Snell v6** | 22.57G / 64.6k / 54.4M | 15.69G / 59.8k / 86.9M | 15.20G / 57.6k / 77.1M | 21.17G / 61.3k / 23.5M | 14.49G / 57.7k / 57.6M |
| **Hysteria2** | 6.22G / 77.9k / 76.4M | 3.55G / 68.8k / 114.0M | 3.61G / 66.3k / 104.4M | 3.39G / 77.0k / 43.7M | 3.08G / 69.1k / 79.4M |
| **Trojan+TLS** | 29.53G / 87.6k / 60.6M | 18.05G / 79.6k / 113.7M | 18.76G / 75.7k / 100.4M | 19.11G / 87.8k / 25.9M | 13.46G / 80.4k / 59.5M |
| **VMess** | 19.96G / 80.7k / 55.8M | 16.62G / 76.2k / 105.9M | 16.03G / 73.4k / 96.2M | - | - |
| **AnyTLS** | 21.45G / 85.7k / 62.6M | 19.03G / 73.9k / 94.9M | 19.05G / 69.6k / 86.2M | - | - |
| **TUIC** | 5.37G / 79.6k / 75.8M | 3.61G / 69.1k / 110.6M | 3.64G / 65.8k / 100.4M | - | - |
| **Naive** | 13.66G / 86.6k / 57.6M | - | - | - | - |
| **TrustTunnel H2** | 14.48G / 83.4k / 48.1M | - | - | - | - |
| **TrustTunnel H3** | 4.49G / 74.4k / 126.9M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +118.4% (honk better) | +57.5% (honk better) | -55.3% (honk better) |
| Direct (honk eBPF vs honk TUN) | +291.7% (honk better) | +55.6% (honk better) | -51.4% (honk better) |
| Direct (honk TProxy vs concord TProxy) | -0.5% (concord better) | +5.2% (honk better) | +62.1% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -40.9% (sing-box better) | +13.9% (honk better) | +23.4% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +13.3% (honk better) | +18.6% (honk better) | -55.8% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +78.2% (honk better) | +59.8% (honk better) | -55.1% (honk better) |
| Direct (honk TUN vs concord TUN system) | -35.3% (concord better) | -0.1% (concord better) | +119.4% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +131.4% (honk better) | +77.2% (honk better) | -40.1% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +54.1% (honk better) | +9.0% (honk better) | -51.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +60.2% (honk better) | +15.0% (honk better) | -45.6% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +48.3% (honk better) | +7.8% (honk better) | -48.1% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +52.8% (honk better) | +14.3% (honk better) | -43.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +64.0% (honk better) | +6.3% (honk better) | -36.6% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +64.6% (honk better) | +12.4% (honk better) | -30.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +46.7% (honk better) | +6.8% (honk better) | -43.8% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +45.0% (honk better) | +11.6% (honk better) | -36.1% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +43.8% (honk better) | +8.0% (honk better) | -37.4% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +48.5% (honk better) | +12.2% (honk better) | -29.4% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +75.4% (honk better) | +13.2% (honk better) | -33.0% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +72.5% (honk better) | +17.5% (honk better) | -26.8% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +116.4% (honk better) | +53.8% (honk better) | +90.2% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +153.4% (honk better) | +55.4% (honk better) | +6.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +64.0% (honk better) | -1.0% (concord better) | +104.0% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +110.6% (honk better) | +7.0% (honk better) | -8.5% (honk better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +45.0% (honk better) | -2.3% (concord better) | +112.7% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +87.7% (honk better) | +5.4% (honk better) | -2.5% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +2.7% (honk better) | -2.5% (concord better) | +147.1% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +56.9% (honk better) | +5.5% (honk better) | -4.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -10.7% (concord better) | -2.7% (concord better) | +117.4% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +53.8% (honk better) | +5.4% (honk better) | -11.9% (honk better) |
| Snell v6 (honk eBPF vs concord TProxy) | +6.6% (honk better) | +5.4% (honk better) | +131.8% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +55.7% (honk better) | +11.9% (honk better) | -5.5% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +83.7% (honk better) | +1.1% (honk better) | +74.9% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +101.9% (honk better) | +12.6% (honk better) | -3.8% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 168
  bar [134.271, 34.278, 65.75, 61.744, 61.485, 58.018, 19.231, 62.037, 52.994, 28.187, 18.292, 17.599, 17.189, 13.381, 24.417, 16.468, 15.977, 16.835, 13.011, 27.192, 16.585, 16.52, 26.485, 17.326, 29.589, 20.165, 20.4, 33.152, 19.234, 22.566, 15.694, 15.197, 21.17, 14.489, 6.225, 3.55, 3.608, 3.388, 3.083, 29.531, 18.046, 18.76, 19.111, 13.462, 19.958, 16.617, 16.034, 21.445, 19.026, 19.051, 5.371, 3.614, 3.64, 13.659, 14.479, 4.487]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 292
  bar [51.1, 105.18, 37.66, 43.55, 114.39, 85.26, 234.17, 26.87, 47.95, 54.38, 112.23, 100.01, 26.66, 59.43, 58.59, 112.92, 102.95, 27.55, 60.12, 56.04, 88.36, 80.48, 22.68, 58.38, 51.24, 91.11, 80.23, 23.57, 58.18, 54.43, 86.91, 77.11, 23.48, 57.61, 76.38, 113.97, 104.41, 43.68, 79.42, 60.63, 113.67, 100.41, 25.93, 59.46, 55.81, 105.93, 96.24, 62.58, 94.86, 86.2, 75.8, 110.58, 100.43, 57.63, 48.12, 126.87]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 225485
  bar [187904.4, 120786.9, 125748.2, 128476.3, 119316.6, 106048.6, 75594.4, 122180.2, 120911.0, 86259.1, 79157.9, 75006.8, 87097.5, 80647.2, 82564.6, 76609.9, 72248.0, 84476.9, 78319.7, 82492.9, 77618.0, 73395.7, 84620.8, 78174.1, 84121.6, 78752.1, 75382.6, 86485.0, 79785.5, 64580.3, 59800.4, 57579.4, 61297.4, 57700.1, 77859.7, 68775.2, 66251.4, 77003.1, 69130.0, 87606.9, 79625.1, 75728.3, 87834.7, 80409.2, 80716.9, 76184.8, 73363.4, 85711.8, 73947.9, 69565.5, 79628.7, 69085.6, 65811.8, 86552.7, 83358.2, 74448.2]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 20356 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 91 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2557, `ns_proxy.Tcp.RetransSegs` 7 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 4 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1171, `ns_proxy.Tcp.RetransSegs` 41550, `ns_upstream.TcpExt.PruneCalled` 2 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 237, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 32779, `ns_proxy.Tcp.RetransSegs` 29077, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2515 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 831, `ns_proxy.Tcp.RetransSegs` 10578 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 888, `ns_proxy.Tcp.RetransSegs` 27780, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 360 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1621 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 92 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6959, `ns_proxy.Tcp.RetransSegs` 17967 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 305, `ns_proxy.Tcp.RetransSegs` 6 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5719, `ns_proxy.Tcp.RetransSegs` 1298, `ns_upstream.Tcp.RetransSegs` 29 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 372 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6161, `ns_proxy.Tcp.RetransSegs` 2000, `ns_upstream.Tcp.RetransSegs` 5223, `ns_upstream.TcpExt.PruneCalled` 10 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 385 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2923, `ns_proxy.Tcp.RetransSegs` 1252, `ns_upstream.Tcp.RetransSegs` 5351 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2601, `ns_proxy.Tcp.RetransSegs` 171, `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4882, `ns_proxy.Tcp.RetransSegs` 54, `ns_upstream.Tcp.RetransSegs` 77 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 15 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6040, `ns_proxy.Tcp.RetransSegs` 493, `ns_upstream.Tcp.RetransSegs` 77 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 6, `ns_upstream.Tcp.RetransSegs` 303 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6588, `ns_proxy.Tcp.RetransSegs` 1575, `ns_upstream.Tcp.RetransSegs` 4533 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 209 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2551, `ns_proxy.Tcp.RetransSegs` 2181, `ns_upstream.Tcp.RetransSegs` 5316 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2681, `ns_proxy.Tcp.RetransSegs` 201, `ns_upstream.Tcp.RetransSegs` 47 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2425, `ns_proxy.Tcp.RetransSegs` 78, `ns_upstream.Tcp.RetransSegs` 36 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5550, `ns_proxy.Tcp.RetransSegs` 941, `ns_upstream.Tcp.RetransSegs` 18 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 162 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3383, `ns_proxy.Tcp.RetransSegs` 1665, `ns_upstream.Tcp.RetransSegs` 5065 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 318 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1960, `ns_proxy.Tcp.RetransSegs` 2468, `ns_upstream.Tcp.RetransSegs` 5535, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 18, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4856, `ns_proxy.Tcp.RetransSegs` 764, `ns_upstream.Tcp.RetransSegs` 70 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1428, `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5630, `ns_proxy.Tcp.RetransSegs` 69, `ns_upstream.Tcp.RetransSegs` 38 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5628, `ns_proxy.Tcp.RetransSegs` 1179, `ns_upstream.Tcp.RetransSegs` 30 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 245 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6184, `ns_proxy.Tcp.RetransSegs` 1532, `ns_upstream.Tcp.RetransSegs` 4000, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 157 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3549, `ns_proxy.Tcp.RetransSegs` 816, `ns_upstream.Tcp.RetransSegs` 4869, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6993, `ns_proxy.Tcp.RetransSegs` 2161, `ns_upstream.Tcp.RetransSegs` 41 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 45, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5140, `ns_proxy.Tcp.RetransSegs` 104, `ns_upstream.Tcp.RetransSegs` 49 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 16 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4414, `ns_proxy.Tcp.RetransSegs` 486, `ns_upstream.Tcp.RetransSegs` 9 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6097, `ns_proxy.Tcp.RetransSegs` 284, `ns_upstream.Tcp.RetransSegs` 41 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3736, `ns_proxy.Tcp.RetransSegs` 296, `ns_upstream.Tcp.RetransSegs` 65 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5731, `ns_proxy.Tcp.RetransSegs` 701, `ns_upstream.Tcp.RetransSegs` 15 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 34, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3498, `ns_proxy.Tcp.RetransSegs` 132, `ns_upstream.Tcp.RetransSegs` 44 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 233, `ns_upstream.Tcp.RetransSegs` 13 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4124 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 21 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 440, `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1494 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 715, `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5939, `ns_proxy.Tcp.RetransSegs` 1353, `ns_upstream.Tcp.RetransSegs` 10 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 329 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6578, `ns_proxy.Tcp.RetransSegs` 2281, `ns_upstream.Tcp.RetransSegs` 6760 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 90, `ns_upstream.Tcp.RetransSegs` 468 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3263, `ns_proxy.Tcp.RetransSegs` 2656, `ns_upstream.Tcp.RetransSegs` 6297, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 30 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4122, `ns_proxy.Tcp.RetransSegs` 163, `ns_upstream.Tcp.RetransSegs` 77 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2867, `ns_proxy.Tcp.RetransSegs` 58, `ns_upstream.Tcp.RetransSegs` 23 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 711 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3467, `ns_proxy.Tcp.RetransSegs` 956, `ns_upstream.Tcp.RetransSegs` 1178 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 319 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7331, `ns_proxy.Tcp.RetransSegs` 1140, `ns_upstream.Tcp.RetransSegs` 7561 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 342 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3540, `ns_proxy.Tcp.RetransSegs` 1242, `ns_upstream.Tcp.RetransSegs` 7063, `ns_upstream.TcpExt.PruneCalled` 10 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4971, `ns_proxy.Tcp.RetransSegs` 1868, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 44 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6896, `ns_proxy.Tcp.RetransSegs` 1227, `ns_upstream.Tcp.RetransSegs` 250 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 9 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3303, `ns_proxy.Tcp.RetransSegs` 1303, `ns_upstream.Tcp.RetransSegs` 459 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 127, `ns_upstream.Tcp.RetransSegs` 249 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3915 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 20 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11 |
| `honk_naive` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 15 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 489 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 299, `ns_upstream.Tcp.RetransSegs` 15 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 766 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4612, `ns_upstream.Tcp.RetransSegs` 52 |
