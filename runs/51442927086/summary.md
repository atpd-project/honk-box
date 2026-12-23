# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `47.75 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 79.8 | 43.51 | 49.27 | 132.757 | 0.1 | 190879.6 / 2.85 | 27962.6 | 372358.7 / 0.13 | 0.1 | 89944.2 (0.769) | 44.38 |
| `honk_tun_direct` | 37.1 | 42.1 | 95.36 | 53.538 | 156.3 | 126238.1 / 3.44 | 30144.4 | 148525.2 / 0.318 | 105.4 | 70616.2 (0.963) | 70.09 |
| `honk_tun_redirect_direct` | 65.7 | 42.78 | 46.9 | 66.564 | 76.1 | 127661.5 / 2.39 | 20561.4 | 141324.8 / 0.364 | 104.0 | 80808.8 (0.491) | 46.9 |
| `honk_tproxy_direct` | 39.3 | 39.15 | 49.21 | 63.871 | 73.8 | 132631.0 / 2.28 | 21842.4 | 144317.4 / 0.315 | 86.8 | 74589.3 (0.644) | 48.71 |
| `singbox_ebpf_socket_assign_direct` | 150.1 | 64.88 | 116.79 | 66.323 | 79.4 | 122057.4 / 2.9 | 8229.6 | 79646.0 / 0.873 | 157.2 | 37558.0 (1.052) | 106.92 |
| `singbox_tun_go_direct` | 176.1 | 62.17 | 86.34 | 64.347 | 84.0 | 113401.5 / 2.98 | 6555.1 | 93580.1 / 0.339 | 56.8 | 35738.0 (0.835) | 83.82 |
| `singbox_tun_go_pure_direct` | 51.2 | 60.89 | 234.59 | 19.208 | 101.4 | 74206.5 / 2.53 | 9118.4 | 108870.7 / 0.277 | 56.3 | 67899.6 (0.802) | 88.7 |
| `concord_tproxy_direct` | 23.3 | 17.77 | 27.92 | 61.331 | 75.0 | 122307.6 / 2.51 | 11243.6 | 135487.7 / 0.327 | 104.5 | 70115.2 (0.612) | 20.02 |
| `concord_tun_system_direct` | 25.2 | 18.92 | 47.85 | 53.572 | 158.3 | 120407.0 / 3.56 | 20267.1 | 134389.9 / 0.383 | 103.9 | 68139.7 (0.671) | 24.69 |
| `honk_vless_tls` | 81.1 | 47.74 | 63.51 | 26.811 | 135.5 | 87696.7 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 137.7 | 66.2 | 106.69 | 17.636 | 122.8 | 76759.6 / 4.1 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 123.6 | 63.02 | 99.2 | 17.242 | 124.9 | 73445.1 / 4.24 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.1 | 20.98 | 26.11 | 17.193 | 180.5 | 86275.4 / 3.18 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.6 | 22.29 | 59.6 | 12.79 | 195.0 | 80080.2 / 3.23 | - | - | - | - | - |
| `honk_vless_vision` | 87.7 | 48.98 | 62.47 | 27.0 | 136.5 | 87389.3 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 148.6 | 67.34 | 114.7 | 16.569 | 135.8 | 76031.4 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 137.2 | 63.42 | 102.59 | 16.313 | 138.5 | 72714.7 / 4.26 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 24.1 | 20.54 | 26.89 | 16.572 | 178.7 | 84029.0 / 3.24 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.3 | 22.36 | 60.06 | 12.737 | 194.6 | 78905.2 / 3.28 | - | - | - | - | - |
| `honk_ss_aead` | 85.5 | 44.8 | 57.14 | 29.242 | 137.7 | 85780.3 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 135.3 | 65.27 | 87.63 | 16.804 | 123.4 | 76665.9 / 3.92 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 120.9 | 62.39 | 79.48 | 16.547 | 122.5 | 73021.3 / 4.1 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.3 | 19.25 | 22.2 | 26.759 | 148.8 | 85027.4 / 3.3 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 24.0 | 20.87 | 58.54 | 16.731 | 183.2 | 78071.3 / 3.3 | - | - | - | - | - |
| `honk_ss_2022` | 84.8 | 45.77 | 68.09 | 28.951 | 134.8 | 85319.5 / 3.3 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 147.1 | 65.22 | 89.43 | 19.228 | 125.9 | 77356.9 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 133.4 | 62.92 | 80.61 | 20.143 | 127.1 | 74159.4 / 4.08 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.4 | 19.29 | 23.31 | 31.528 | 139.5 | 86740.4 / 3.25 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.2 | 20.77 | 58.45 | 18.534 | 184.3 | 80040.8 / 3.24 | - | - | - | - | - |
| `honk_snell_v6` | 84.4 | 45.79 | 64.27 | 22.28 | 147.8 | 65008.8 / 4.11 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 146.0 | 66.56 | 86.84 | 15.442 | 178.7 | 59870.4 / 5.14 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 132.4 | 63.11 | 77.54 | 15.21 | 178.4 | 57225.7 / 5.36 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.3 | 19.33 | 23.75 | 20.789 | 154.9 | 61235.1 / 4.48 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.6 | 20.51 | 57.78 | 14.42 | 182.3 | 57620.1 / 4.76 | - | - | - | - | - |
| `honk_hy2` | 84.8 | 47.61 | 82.73 | 6.344 | 119.1 | 77176.6 / 3.19 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 163.9 | 68.63 | 110.24 | 3.5 | 125.5 | 68360.6 / 3.8 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 135.3 | 65.8 | 103.8 | 3.479 | 127.6 | 65797.1 / 3.95 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.0 | 21.95 | 44.01 | 3.389 | 119.5 | 76153.0 / 3.19 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.6 | 23.07 | 79.04 | 3.119 | 128.9 | 67807.1 / 3.49 | - | - | - | - | - |
| `honk_trojan` | 84.6 | 47.86 | 60.31 | 31.35 | 137.3 | 89424.3 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 147.3 | 66.25 | 110.11 | 18.755 | 124.4 | 79910.6 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 132.3 | 63.25 | 103.82 | 18.253 | 126.4 | 75231.6 / 4.15 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.4 | 20.71 | 25.89 | 18.642 | 180.6 | 87990.7 / 3.11 | - | - | - | - | - |
| `concord_tun_system_trojan` | 23.7 | 22.06 | 59.42 | 13.499 | 195.2 | 81158.5 / 3.21 | - | - | - | - | - |
| `honk_vmess` | 85.4 | 47.09 | 62.49 | 20.145 | 142.8 | 82901.3 / 3.18 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 160.9 | 66.11 | 110.66 | 16.515 | 117.2 | 75845.0 / 3.99 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 132.8 | 61.79 | 95.59 | 16.748 | 120.0 | 72250.9 / 4.19 | - | - | - | - | - |
| `honk_anytls` | 77.3 | 47.92 | 68.45 | 21.876 | 138.0 | 87758.0 / 3.19 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 149.4 | 65.89 | 94.64 | 18.388 | 143.2 | 72026.6 / 4.34 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 160.6 | 63.45 | 85.53 | 17.958 | 146.5 | 68911.3 / 4.46 | - | - | - | - | - |
| `honk_tuic` | 96.7 | 47.27 | 82.89 | 5.611 | 113.0 | 79789.5 / 3.11 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 136.2 | 67.22 | 108.57 | 3.645 | 127.4 | 68778.0 / 3.78 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 133.5 | 64.74 | 99.47 | 3.615 | 128.8 | 66121.7 / 3.88 | - | - | - | - | - |
| `honk_naive` | 87.8 | 48.17 | 65.66 | 13.9 | 132.8 | 89648.3 / 2.67 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 91.0 | 47.13 | 60.46 | 15.28 | 158.4 | 85749.4 / 3.19 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 86.2 | 49.2 | 134.19 | 4.561 | 70.3 | 75607.3 / 3.65 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 132.76G / 190.9k / 49.3M | 66.32G / 122.1k / 116.8M | 64.35G / 113.4k / 86.3M | 61.33G / 122.3k / 27.9M | 53.57G / 120.4k / 47.9M |
| **VLESS+TLS** | 26.81G / 87.7k / 63.5M | 17.64G / 76.8k / 106.7M | 17.24G / 73.4k / 99.2M | 17.19G / 86.3k / 26.1M | 12.79G / 80.1k / 59.6M |
| **VLESS+Vision** | 27.00G / 87.4k / 62.5M | 16.57G / 76.0k / 114.7M | 16.31G / 72.7k / 102.6M | 16.57G / 84.0k / 26.9M | 12.74G / 78.9k / 60.1M |
| **SS AEAD** | 29.24G / 85.8k / 57.1M | 16.80G / 76.7k / 87.6M | 16.55G / 73.0k / 79.5M | 26.76G / 85.0k / 22.2M | 16.73G / 78.1k / 58.5M |
| **SS-2022** | 28.95G / 85.3k / 68.1M | 19.23G / 77.4k / 89.4M | 20.14G / 74.2k / 80.6M | 31.53G / 86.7k / 23.3M | 18.53G / 80.0k / 58.5M |
| **Snell v6** | 22.28G / 65.0k / 64.3M | 15.44G / 59.9k / 86.8M | 15.21G / 57.2k / 77.5M | 20.79G / 61.2k / 23.8M | 14.42G / 57.6k / 57.8M |
| **Hysteria2** | 6.34G / 77.2k / 82.7M | 3.50G / 68.4k / 110.2M | 3.48G / 65.8k / 103.8M | 3.39G / 76.2k / 44.0M | 3.12G / 67.8k / 79.0M |
| **Trojan+TLS** | 31.35G / 89.4k / 60.3M | 18.75G / 79.9k / 110.1M | 18.25G / 75.2k / 103.8M | 18.64G / 88.0k / 25.9M | 13.50G / 81.2k / 59.4M |
| **VMess** | 20.14G / 82.9k / 62.5M | 16.52G / 75.8k / 110.7M | 16.75G / 72.3k / 95.6M | - | - |
| **AnyTLS** | 21.88G / 87.8k / 68.5M | 18.39G / 72.0k / 94.6M | 17.96G / 68.9k / 85.5M | - | - |
| **TUIC** | 5.61G / 79.8k / 82.9M | 3.65G / 68.8k / 108.6M | 3.62G / 66.1k / 99.5M | - | - |
| **Naive** | 13.90G / 89.6k / 65.7M | - | - | - | - |
| **TrustTunnel H2** | 15.28G / 85.7k / 60.5M | - | - | - | - |
| **TrustTunnel H3** | 4.56G / 75.6k / 134.2M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +100.2% (honk better) | +56.4% (honk better) | -57.8% (honk better) |
| Direct (honk eBPF vs honk TUN) | +148.0% (honk better) | +51.2% (honk better) | -48.3% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +4.1% (honk better) | +8.4% (honk better) | +76.3% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -16.8% (sing-box better) | +11.3% (honk better) | +10.4% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +3.4% (honk better) | +12.6% (honk better) | -45.7% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +178.7% (honk better) | +70.1% (honk better) | -59.4% (honk better) |
| Direct (honk TUN vs concord TUN system) | -0.1% (concord better) | +4.8% (honk better) | +99.3% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +106.3% (honk better) | +68.3% (honk better) | -42.9% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +52.0% (honk better) | +14.2% (honk better) | -40.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +55.5% (honk better) | +19.4% (honk better) | -36.0% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +63.0% (honk better) | +14.9% (honk better) | -45.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +65.5% (honk better) | +20.2% (honk better) | -39.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +74.0% (honk better) | +11.9% (honk better) | -34.8% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +76.7% (honk better) | +17.5% (honk better) | -28.1% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +50.6% (honk better) | +10.3% (honk better) | -23.9% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +43.7% (honk better) | +15.0% (honk better) | -15.5% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +44.3% (honk better) | +8.6% (honk better) | -26.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +46.5% (honk better) | +13.6% (honk better) | -17.1% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +81.3% (honk better) | +12.9% (honk better) | -25.0% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +82.4% (honk better) | +17.3% (honk better) | -20.3% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +116.5% (honk better) | +56.1% (honk better) | +76.5% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +147.8% (honk better) | +58.5% (honk better) | +3.0% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +55.9% (honk better) | +1.6% (honk better) | +143.2% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +109.6% (honk better) | +9.5% (honk better) | +6.6% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +62.9% (honk better) | +4.0% (honk better) | +132.3% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +112.0% (honk better) | +10.8% (honk better) | +4.0% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +9.3% (honk better) | +0.9% (honk better) | +157.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +74.8% (honk better) | +9.9% (honk better) | -2.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -8.2% (concord better) | -1.6% (concord better) | +192.1% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +56.2% (honk better) | +6.6% (honk better) | +16.5% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +7.2% (honk better) | +6.2% (honk better) | +170.6% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +54.5% (honk better) | +12.8% (honk better) | +11.2% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +87.2% (honk better) | +1.3% (honk better) | +88.0% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +103.4% (honk better) | +13.8% (honk better) | +4.7% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 166
  bar [132.757, 53.538, 66.564, 63.871, 66.323, 64.347, 19.208, 61.331, 53.572, 26.811, 17.636, 17.242, 17.193, 12.79, 27.0, 16.569, 16.313, 16.572, 12.737, 29.242, 16.804, 16.547, 26.759, 16.731, 28.951, 19.228, 20.143, 31.528, 18.534, 22.28, 15.442, 15.21, 20.789, 14.42, 6.344, 3.5, 3.479, 3.389, 3.119, 31.35, 18.755, 18.253, 18.642, 13.499, 20.145, 16.515, 16.748, 21.876, 18.388, 17.958, 5.611, 3.645, 3.615, 13.9, 15.28, 4.561]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 293
  bar [49.27, 95.36, 46.9, 49.21, 116.79, 86.34, 234.59, 27.92, 47.85, 63.51, 106.69, 99.2, 26.11, 59.6, 62.47, 114.7, 102.59, 26.89, 60.06, 57.14, 87.63, 79.48, 22.2, 58.54, 68.09, 89.43, 80.61, 23.31, 58.45, 64.27, 86.84, 77.54, 23.75, 57.78, 82.73, 110.24, 103.8, 44.01, 79.04, 60.31, 110.11, 103.82, 25.89, 59.42, 62.49, 110.66, 95.59, 68.45, 94.64, 85.53, 82.89, 108.57, 99.47, 65.66, 60.46, 134.19]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 229055
  bar [190879.6, 126238.1, 127661.5, 132631.0, 122057.4, 113401.5, 74206.5, 122307.6, 120407.0, 87696.7, 76759.6, 73445.1, 86275.4, 80080.2, 87389.3, 76031.4, 72714.7, 84029.0, 78905.2, 85780.3, 76665.9, 73021.3, 85027.4, 78071.3, 85319.5, 77356.9, 74159.4, 86740.4, 80040.8, 65008.8, 59870.4, 57225.7, 61235.1, 57620.1, 77176.6, 68360.6, 65797.1, 76153.0, 67807.1, 89424.3, 79910.6, 75231.6, 87990.7, 81158.5, 82901.3, 75845.0, 72250.9, 87758.0, 72026.6, 68911.3, 79789.5, 68778.0, 66121.7, 89648.3, 85749.4, 75607.3]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7812 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 540, `ns_proxy.Tcp.RetransSegs` 9 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1234, `ns_proxy.Tcp.RetransSegs` 38548, `ns_upstream.TcpExt.PruneCalled` 2 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 654 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 895, `ns_proxy.Tcp.RetransSegs` 25684, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3744 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 770, `ns_proxy.Tcp.RetransSegs` 8179 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 530 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 848, `ns_proxy.Tcp.RetransSegs` 24510 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 495 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1293 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 52 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 874, `ns_proxy.Tcp.RetransSegs` 25588 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_proxy.Tcp.RetransSegs` 3 |
| `honk_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5057, `ns_proxy.Tcp.RetransSegs` 945, `ns_upstream.Tcp.RetransSegs` 18 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 328 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6796, `ns_proxy.Tcp.RetransSegs` 959, `ns_upstream.Tcp.RetransSegs` 5138 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 492 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2952, `ns_proxy.Tcp.RetransSegs` 1141, `ns_upstream.Tcp.RetransSegs` 4039 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2694, `ns_proxy.Tcp.RetransSegs` 179, `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3947, `ns_proxy.Tcp.RetransSegs` 79, `ns_upstream.Tcp.RetransSegs` 86 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5243, `ns_proxy.Tcp.RetransSegs` 833, `ns_upstream.Tcp.RetransSegs` 16 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 290 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5348, `ns_proxy.Tcp.RetransSegs` 2029, `ns_upstream.Tcp.RetransSegs` 4116, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 6, `ns_upstream.Tcp.RetransSegs` 433 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2445, `ns_proxy.Tcp.RetransSegs` 1738, `ns_upstream.Tcp.RetransSegs` 4472, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2228, `ns_proxy.Tcp.RetransSegs` 166, `ns_upstream.Tcp.RetransSegs` 60 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2838, `ns_proxy.Tcp.RetransSegs` 53, `ns_upstream.Tcp.RetransSegs` 45 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5655, `ns_proxy.Tcp.RetransSegs` 687, `ns_upstream.Tcp.RetransSegs` 18 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 203 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3256, `ns_proxy.Tcp.RetransSegs` 914, `ns_upstream.Tcp.RetransSegs` 3002, `ns_upstream.TcpExt.PruneCalled` 9 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 57, `ns_upstream.Tcp.RetransSegs` 208 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1879, `ns_proxy.Tcp.RetransSegs` 1042, `ns_upstream.Tcp.RetransSegs` 5892, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 19, `ns_upstream.Tcp.RetransSegs` 33 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4443, `ns_proxy.Tcp.RetransSegs` 780, `ns_upstream.Tcp.RetransSegs` 29 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 765, `ns_upstream.Tcp.RetransSegs` 24 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9912, `ns_proxy.Tcp.RetransSegs` 56, `ns_upstream.Tcp.RetransSegs` 32 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 25 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5676, `ns_proxy.Tcp.RetransSegs` 583, `ns_upstream.Tcp.RetransSegs` 21 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 267 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6743, `ns_proxy.Tcp.RetransSegs` 4260, `ns_upstream.Tcp.RetransSegs` 4184, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 33, `ns_upstream.Tcp.RetransSegs` 165 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3655, `ns_proxy.Tcp.RetransSegs` 2493, `ns_upstream.Tcp.RetransSegs` 4534 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 11, `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6354, `ns_proxy.Tcp.RetransSegs` 1688, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6364, `ns_proxy.Tcp.RetransSegs` 85, `ns_upstream.Tcp.RetransSegs` 26 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 16 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5120, `ns_proxy.Tcp.RetransSegs` 1184, `ns_upstream.Tcp.RetransSegs` 8 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6216, `ns_proxy.Tcp.RetransSegs` 279, `ns_upstream.Tcp.RetransSegs` 30 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 66, `ns_upstream.Tcp.RetransSegs` 7 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3781, `ns_proxy.Tcp.RetransSegs` 344, `ns_upstream.Tcp.RetransSegs` 48 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 22, `ns_upstream.Tcp.RetransSegs` 4 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4075, `ns_proxy.Tcp.RetransSegs` 788, `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2665, `ns_proxy.Tcp.RetransSegs` 120, `ns_upstream.Tcp.RetransSegs` 84 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 249, `ns_upstream.Tcp.RetransSegs` 21 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3844 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 19 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 442, `ns_upstream.Tcp.RetransSegs` 38 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1798 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 140, `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 75 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5781, `ns_proxy.Tcp.RetransSegs` 1656, `ns_upstream.Tcp.RetransSegs` 12 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 466 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7247, `ns_proxy.Tcp.RetransSegs` 1245, `ns_upstream.Tcp.RetransSegs` 6820, `ns_upstream.TcpExt.PruneCalled` 9 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 551 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3594, `ns_proxy.Tcp.RetransSegs` 1557, `ns_upstream.Tcp.RetransSegs` 5888, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4571, `ns_proxy.Tcp.RetransSegs` 168, `ns_upstream.Tcp.RetransSegs` 22 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 90, `ns_upstream.Tcp.RetransSegs` 4 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3092, `ns_proxy.Tcp.RetransSegs` 70, `ns_upstream.Tcp.RetransSegs` 19 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 436 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3142, `ns_proxy.Tcp.RetransSegs` 479, `ns_upstream.Tcp.RetransSegs` 456, `ns_upstream.TcpExt.PruneCalled` 8 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 362 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6306, `ns_proxy.Tcp.RetransSegs` 1897, `ns_upstream.Tcp.RetransSegs` 7551 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 443 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3621, `ns_proxy.Tcp.RetransSegs` 1101, `ns_upstream.Tcp.RetransSegs` 5456 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 131 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5072, `ns_proxy.Tcp.RetransSegs` 468, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 68 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6942, `ns_proxy.Tcp.RetransSegs` 2409, `ns_upstream.Tcp.RetransSegs` 371 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2741, `ns_proxy.Tcp.RetransSegs` 1902, `ns_upstream.Tcp.RetransSegs` 396 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 631, `ns_upstream.Tcp.RetransSegs` 263 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3845, `ns_upstream.Tcp.RetransSegs` 2 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3, `ns_upstream.Tcp.RetransSegs` 77 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 360, `ns_upstream.Tcp.RetransSegs` 57 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 782, `ns_upstream.Tcp.RetransSegs` 11 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4755, `ns_upstream.Tcp.RetransSegs` 14 |
