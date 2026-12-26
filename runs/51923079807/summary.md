# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.09 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 90.2 | 44.71 | 57.74 | 135.35 | 0.1 | 189735.9 / 2.79 | 25325.0 | 345306.0 / 0.135 | 0.1 | 91370.6 (0.784) | 45.56 |
| `honk_tun_direct` | 36.8 | 42.95 | 94.99 | 54.961 | 157.7 | 124733.5 / 3.56 | 29353.1 | 144394.2 / 0.366 | 107.4 | 68619.3 (1.005) | 71.33 |
| `honk_tun_redirect_direct` | 65.2 | 40.55 | 45.68 | 65.858 | 77.8 | 124510.3 / 2.57 | 20766.5 | 134198.0 / 0.395 | 97.1 | 80534.6 (0.463) | 45.61 |
| `honk_tproxy_direct` | 37.9 | 39.62 | 52.25 | 67.46 | 73.9 | 133366.0 / 2.31 | 21575.6 | 140211.8 / 0.321 | 87.1 | 74969.9 (0.64) | 52.07 |
| `singbox_ebpf_socket_assign_direct` | 147.0 | 64.67 | 114.43 | 68.802 | 82.4 | 122652.1 / 2.91 | 9245.1 | 78912.8 / 0.886 | 157.3 | 37236.5 (1.042) | 102.93 |
| `singbox_tun_go_direct` | 175.7 | 61.27 | 87.13 | 67.412 | 85.4 | 114030.8 / 3.02 | 6316.7 | 93924.6 / 0.316 | 56.7 | 36109.1 (0.786) | 87.13 |
| `singbox_tun_go_pure_direct` | 52.0 | 61.16 | 234.91 | 19.998 | 101.2 | 76414.9 / 2.48 | 8510.7 | 108201.3 / 0.274 | 56.3 | 68497.2 (0.788) | 88.98 |
| `concord_tproxy_direct` | 23.0 | 17.95 | 27.68 | 63.027 | 76.6 | 123968.1 / 2.49 | 11552.0 | 137696.1 / 0.309 | 105.4 | 71330.2 (0.601) | 19.79 |
| `concord_tun_system_direct` | 23.7 | 18.76 | 47.88 | 51.545 | 156.4 | 120014.7 / 3.59 | 20250.2 | 133844.9 / 0.377 | 105.3 | 67733.5 (0.671) | 24.81 |
| `honk_vless_tls` | 89.3 | 47.89 | 63.82 | 27.445 | 136.8 | 88365.6 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 150.0 | 67.05 | 109.16 | 17.758 | 123.4 | 78608.4 / 3.97 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 135.8 | 64.16 | 103.73 | 17.395 | 124.3 | 74673.3 / 4.12 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.6 | 20.82 | 27.15 | 18.206 | 180.5 | 88054.5 / 3.16 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.5 | 22.38 | 59.66 | 13.366 | 194.8 | 81379.6 / 3.18 | - | - | - | - | - |
| `honk_vless_vision` | 85.8 | 48.46 | 63.18 | 30.525 | 137.0 | 89423.4 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 148.0 | 67.15 | 110.12 | 17.592 | 137.3 | 78327.7 / 3.99 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 120.2 | 62.94 | 98.93 | 17.501 | 138.4 | 74731.7 / 4.18 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.7 | 20.89 | 26.93 | 18.533 | 180.9 | 86474.8 / 3.17 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.9 | 22.13 | 59.8 | 13.723 | 194.4 | 80180.8 / 3.27 | - | - | - | - | - |
| `honk_ss_aead` | 84.6 | 46.54 | 58.56 | 30.842 | 137.4 | 87034.2 / 3.3 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 146.1 | 66.12 | 90.01 | 17.992 | 124.6 | 79669.0 / 3.81 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 131.5 | 62.32 | 79.58 | 17.683 | 122.2 | 75676.7 / 3.98 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.9 | 19.32 | 22.9 | 28.024 | 150.6 | 87163.0 / 3.3 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.4 | 20.59 | 58.69 | 18.869 | 179.2 | 80989.3 / 3.21 | - | - | - | - | - |
| `honk_ss_2022` | 98.0 | 46.46 | 70.11 | 31.095 | 135.1 | 86809.3 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 146.2 | 65.55 | 89.09 | 19.993 | 125.5 | 78786.9 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 120.2 | 62.98 | 80.97 | 19.601 | 125.4 | 74097.3 / 4.09 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.0 | 19.28 | 23.27 | 30.163 | 139.5 | 84927.7 / 3.59 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.8 | 20.67 | 58.56 | 18.317 | 183.4 | 77817.5 / 3.66 | - | - | - | - | - |
| `honk_snell_v6` | 89.2 | 46.46 | 63.94 | 22.068 | 148.1 | 64326.2 / 4.27 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 135.8 | 65.83 | 86.36 | 15.588 | 178.3 | 60023.2 / 5.09 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 134.8 | 62.64 | 76.84 | 14.762 | 176.8 | 56847.8 / 5.57 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.2 | 19.15 | 23.75 | 20.35 | 155.0 | 60742.7 / 4.53 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 24.6 | 20.63 | 58.54 | 14.191 | 182.5 | 57617.0 / 4.81 | - | - | - | - | - |
| `honk_hy2` | 82.3 | 49.28 | 86.01 | 6.266 | 117.5 | 75636.2 / 3.54 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 151.2 | 67.88 | 109.43 | 3.531 | 124.3 | 65649.1 / 4.54 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 136.0 | 65.65 | 99.61 | 3.562 | 124.1 | 65024.3 / 4.32 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.6 | 21.9 | 43.65 | 3.458 | 117.8 | 75103.9 / 3.92 | - | - | - | - | - |
| `concord_tun_system_hy2` | 26.4 | 23.03 | 79.27 | 3.037 | 128.8 | 67113.2 / 3.79 | - | - | - | - | - |
| `honk_trojan` | 93.1 | 48.27 | 63.52 | 29.086 | 135.1 | 86435.5 / 3.77 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 149.4 | 66.03 | 111.55 | 17.466 | 123.4 | 76719.4 / 4.47 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 135.8 | 62.94 | 104.33 | 17.359 | 123.5 | 73877.3 / 4.35 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.1 | 20.66 | 26.25 | 17.354 | 179.8 | 86136.4 / 3.35 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.4 | 22.15 | 59.73 | 12.975 | 192.6 | 79151.7 / 3.51 | - | - | - | - | - |
| `honk_vmess` | 84.3 | 46.83 | 63.06 | 19.895 | 141.6 | 81949.6 / 3.38 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 147.0 | 65.89 | 110.47 | 16.693 | 118.6 | 75896.1 / 4.12 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 120.2 | 62.75 | 101.42 | 16.063 | 120.1 | 72167.1 / 4.28 | - | - | - | - | - |
| `honk_anytls` | 88.0 | 49.22 | 72.43 | 20.719 | 136.6 | 87360.4 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 134.8 | 66.39 | 94.41 | 18.606 | 144.1 | 71347.8 / 4.45 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 120.5 | 62.99 | 83.77 | 17.878 | 145.5 | 68498.3 / 4.64 | - | - | - | - | - |
| `honk_tuic` | 108.1 | 48.58 | 87.38 | 5.398 | 110.3 | 78042.0 / 3.49 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 151.0 | 67.32 | 113.09 | 3.574 | 125.1 | 68296.4 / 3.92 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 121.2 | 64.44 | 99.29 | 3.54 | 124.8 | 65443.2 / 4.12 | - | - | - | - | - |
| `honk_naive` | 91.6 | 49.03 | 64.25 | 14.197 | 131.0 | 86464.5 / 3.05 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 91.3 | 48.8 | 58.53 | 14.568 | 154.7 | 84732.3 / 3.66 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 89.1 | 49.28 | 133.64 | 4.572 | 69.8 | 74018.6 / 3.95 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 135.35G / 189.7k / 57.7M | 68.80G / 122.7k / 114.4M | 67.41G / 114.0k / 87.1M | 63.03G / 124.0k / 27.7M | 51.55G / 120.0k / 47.9M |
| **VLESS+TLS** | 27.45G / 88.4k / 63.8M | 17.76G / 78.6k / 109.2M | 17.39G / 74.7k / 103.7M | 18.21G / 88.1k / 27.1M | 13.37G / 81.4k / 59.7M |
| **VLESS+Vision** | 30.52G / 89.4k / 63.2M | 17.59G / 78.3k / 110.1M | 17.50G / 74.7k / 98.9M | 18.53G / 86.5k / 26.9M | 13.72G / 80.2k / 59.8M |
| **SS AEAD** | 30.84G / 87.0k / 58.6M | 17.99G / 79.7k / 90.0M | 17.68G / 75.7k / 79.6M | 28.02G / 87.2k / 22.9M | 18.87G / 81.0k / 58.7M |
| **SS-2022** | 31.09G / 86.8k / 70.1M | 19.99G / 78.8k / 89.1M | 19.60G / 74.1k / 81.0M | 30.16G / 84.9k / 23.3M | 18.32G / 77.8k / 58.6M |
| **Snell v6** | 22.07G / 64.3k / 63.9M | 15.59G / 60.0k / 86.4M | 14.76G / 56.8k / 76.8M | 20.35G / 60.7k / 23.8M | 14.19G / 57.6k / 58.5M |
| **Hysteria2** | 6.27G / 75.6k / 86.0M | 3.53G / 65.6k / 109.4M | 3.56G / 65.0k / 99.6M | 3.46G / 75.1k / 43.6M | 3.04G / 67.1k / 79.3M |
| **Trojan+TLS** | 29.09G / 86.4k / 63.5M | 17.47G / 76.7k / 111.5M | 17.36G / 73.9k / 104.3M | 17.35G / 86.1k / 26.2M | 12.97G / 79.2k / 59.7M |
| **VMess** | 19.89G / 81.9k / 63.1M | 16.69G / 75.9k / 110.5M | 16.06G / 72.2k / 101.4M | - | - |
| **AnyTLS** | 20.72G / 87.4k / 72.4M | 18.61G / 71.3k / 94.4M | 17.88G / 68.5k / 83.8M | - | - |
| **TUIC** | 5.40G / 78.0k / 87.4M | 3.57G / 68.3k / 113.1M | 3.54G / 65.4k / 99.3M | - | - |
| **Naive** | 14.20G / 86.5k / 64.2M | - | - | - | - |
| **TrustTunnel H2** | 14.57G / 84.7k / 58.5M | - | - | - | - |
| **TrustTunnel H3** | 4.57G / 74.0k / 133.6M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +96.7% (honk better) | +54.7% (honk better) | -49.5% (honk better) |
| Direct (honk eBPF vs honk TUN) | +146.3% (honk better) | +52.1% (honk better) | -39.2% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +7.0% (honk better) | +7.6% (honk better) | +88.8% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -18.5% (sing-box better) | +9.4% (honk better) | +9.0% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | -2.3% (sing-box better) | +9.2% (honk better) | -47.6% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +174.8% (honk better) | +63.2% (honk better) | -59.6% (honk better) |
| Direct (honk TUN vs concord TUN system) | +6.6% (honk better) | +3.9% (honk better) | +98.4% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +100.8% (honk better) | +66.4% (honk better) | -33.7% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +54.6% (honk better) | +12.4% (honk better) | -41.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +57.8% (honk better) | +18.3% (honk better) | -38.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +73.5% (honk better) | +14.2% (honk better) | -42.6% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +74.4% (honk better) | +19.7% (honk better) | -36.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +71.4% (honk better) | +9.2% (honk better) | -34.9% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +74.4% (honk better) | +15.0% (honk better) | -26.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +55.5% (honk better) | +10.2% (honk better) | -21.3% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +58.6% (honk better) | +17.2% (honk better) | -13.4% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +41.6% (honk better) | +7.2% (honk better) | -26.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +49.5% (honk better) | +13.2% (honk better) | -16.8% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +77.5% (honk better) | +15.2% (honk better) | -21.4% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +75.9% (honk better) | +16.3% (honk better) | -13.7% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +114.7% (honk better) | +53.1% (honk better) | +108.6% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +162.6% (honk better) | +58.1% (honk better) | +20.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +50.7% (honk better) | +0.4% (honk better) | +135.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +105.3% (honk better) | +8.6% (honk better) | +7.0% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +64.7% (honk better) | +3.4% (honk better) | +134.6% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +122.4% (honk better) | +11.5% (honk better) | +5.7% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +10.1% (honk better) | -0.1% (concord better) | +155.7% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +63.5% (honk better) | +7.5% (honk better) | -0.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | +3.1% (honk better) | +2.2% (honk better) | +201.3% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +69.8% (honk better) | +11.6% (honk better) | +19.7% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +8.4% (honk better) | +5.9% (honk better) | +169.2% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +55.5% (honk better) | +11.6% (honk better) | +9.2% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +81.2% (honk better) | +0.7% (honk better) | +97.0% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +106.3% (honk better) | +12.7% (honk better) | +8.5% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 170
  bar [135.35, 54.961, 65.858, 67.46, 68.802, 67.412, 19.998, 63.027, 51.545, 27.445, 17.758, 17.395, 18.206, 13.366, 30.525, 17.592, 17.501, 18.533, 13.723, 30.842, 17.992, 17.683, 28.024, 18.869, 31.095, 19.993, 19.601, 30.163, 18.317, 22.068, 15.588, 14.762, 20.35, 14.191, 6.266, 3.531, 3.562, 3.458, 3.037, 29.086, 17.466, 17.359, 17.354, 12.975, 19.895, 16.693, 16.063, 20.719, 18.606, 17.878, 5.398, 3.574, 3.54, 14.197, 14.568, 4.572]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 293
  bar [57.74, 94.99, 45.68, 52.25, 114.43, 87.13, 234.91, 27.68, 47.88, 63.82, 109.16, 103.73, 27.15, 59.66, 63.18, 110.12, 98.93, 26.93, 59.8, 58.56, 90.01, 79.58, 22.9, 58.69, 70.11, 89.09, 80.97, 23.27, 58.56, 63.94, 86.36, 76.84, 23.75, 58.54, 86.01, 109.43, 99.61, 43.65, 79.27, 63.52, 111.55, 104.33, 26.25, 59.73, 63.06, 110.47, 101.42, 72.43, 94.41, 83.77, 87.38, 113.09, 99.29, 64.25, 58.53, 133.64]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 227683
  bar [189735.9, 124733.5, 124510.3, 133366.0, 122652.1, 114030.8, 76414.9, 123968.1, 120014.7, 88365.6, 78608.4, 74673.3, 88054.5, 81379.6, 89423.4, 78327.7, 74731.7, 86474.8, 80180.8, 87034.2, 79669.0, 75676.7, 87163.0, 80989.3, 86809.3, 78786.9, 74097.3, 84927.7, 77817.5, 64326.2, 60023.2, 56847.8, 60742.7, 57617.0, 75636.2, 65649.1, 65024.3, 75103.9, 67113.2, 86435.5, 76719.4, 73877.3, 86136.4, 79151.7, 81949.6, 75896.1, 72167.1, 87360.4, 71347.8, 68498.3, 78042.0, 68296.4, 65443.2, 86464.5, 84732.3, 74018.6]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 21654 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 136, `ns_proxy.Tcp.RetransSegs` 3 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1399, `ns_proxy.Tcp.RetransSegs` 26927, `ns_upstream.TcpExt.PruneCalled` 6 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 63, `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1097, `ns_proxy.Tcp.RetransSegs` 40481 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 305 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 40634, `ns_proxy.Tcp.RetransSegs` 4045 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 45 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 868, `ns_proxy.Tcp.RetransSegs` 21603, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 461 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1589, `ns_proxy.Tcp.RetransSegs` 3 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 98 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5453, `ns_proxy.Tcp.RetransSegs` 30149, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7, `ns_proxy.Tcp.RetransSegs` 13 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5267, `ns_proxy.Tcp.RetransSegs` 887, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 456 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6898, `ns_proxy.Tcp.RetransSegs` 1148, `ns_upstream.Tcp.RetransSegs` 4973 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 54, `ns_upstream.Tcp.RetransSegs` 303 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2845, `ns_proxy.Tcp.RetransSegs` 1018, `ns_upstream.Tcp.RetransSegs` 4770, `ns_upstream.TcpExt.PruneCalled` 16 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 18 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3201, `ns_proxy.Tcp.RetransSegs` 180, `ns_upstream.Tcp.RetransSegs` 61 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 471 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4320, `ns_proxy.Tcp.RetransSegs` 98, `ns_upstream.Tcp.RetransSegs` 18 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 7 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6146, `ns_proxy.Tcp.RetransSegs` 1311, `ns_upstream.Tcp.RetransSegs` 14 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 524 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7091, `ns_proxy.Tcp.RetransSegs` 2062, `ns_upstream.Tcp.RetransSegs` 6089 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 312 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2820, `ns_proxy.Tcp.RetransSegs` 2557, `ns_upstream.Tcp.RetransSegs` 5577 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3663, `ns_proxy.Tcp.RetransSegs` 184, `ns_upstream.Tcp.RetransSegs` 86 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3215, `ns_proxy.Tcp.RetransSegs` 95, `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 10 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6384, `ns_proxy.Tcp.RetransSegs` 1665, `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 283 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3325, `ns_proxy.Tcp.RetransSegs` 1202, `ns_upstream.Tcp.RetransSegs` 6331 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 271 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1857, `ns_proxy.Tcp.RetransSegs` 1010, `ns_upstream.Tcp.RetransSegs` 5344, `ns_upstream.TcpExt.PruneCalled` 14 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4935, `ns_proxy.Tcp.RetransSegs` 817, `ns_upstream.Tcp.RetransSegs` 45 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 47 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5960, `ns_proxy.Tcp.RetransSegs` 68, `ns_upstream.Tcp.RetransSegs` 21 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 88 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6284, `ns_proxy.Tcp.RetransSegs` 1028, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 210 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6560, `ns_proxy.Tcp.RetransSegs` 2054, `ns_upstream.Tcp.RetransSegs` 3726, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 252 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3470, `ns_proxy.Tcp.RetransSegs` 953, `ns_upstream.Tcp.RetransSegs` 2919, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 11 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6496, `ns_proxy.Tcp.RetransSegs` 1292, `ns_upstream.Tcp.RetransSegs` 60 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 11 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4233, `ns_proxy.Tcp.RetransSegs` 116, `ns_upstream.Tcp.RetransSegs` 34 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4603, `ns_proxy.Tcp.RetransSegs` 797, `ns_upstream.Tcp.RetransSegs` 21 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 13 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5904, `ns_proxy.Tcp.RetransSegs` 301, `ns_upstream.Tcp.RetransSegs` 52 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 8, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 12 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3983, `ns_proxy.Tcp.RetransSegs` 323, `ns_upstream.Tcp.RetransSegs` 35 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3886, `ns_proxy.Tcp.RetransSegs` 872, `ns_upstream.Tcp.RetransSegs` 21 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5497, `ns_proxy.Tcp.RetransSegs` 144, `ns_upstream.Tcp.RetransSegs` 91 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 289, `ns_upstream.Tcp.RetransSegs` 4 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3397, `ns_upstream.Tcp.RetransSegs` 2 |
| `singbox_ebpf_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 36, `ns_upstream.Tcp.RetransSegs` 3 |
| `singbox_tun_go_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 8, `ns_upstream.Tcp.RetransSegs` 4 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 509, `ns_upstream.Tcp.RetransSegs` 8 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1684 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 472, `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 20 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5804, `ns_proxy.Tcp.RetransSegs` 590, `ns_upstream.Tcp.RetransSegs` 45 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 311 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7240, `ns_proxy.Tcp.RetransSegs` 1303, `ns_upstream.Tcp.RetransSegs` 4000, `ns_upstream.TcpExt.PruneCalled` 48 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 415 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2942, `ns_proxy.Tcp.RetransSegs` 2424, `ns_upstream.Tcp.RetransSegs` 5714 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3827, `ns_proxy.Tcp.RetransSegs` 167, `ns_upstream.Tcp.RetransSegs` 86 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2329, `ns_proxy.Tcp.RetransSegs` 83, `ns_upstream.Tcp.RetransSegs` 72 |
| `honk_vmess` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 7, `ns_proxy.Tcp.RetransSegs` 5, `ns_upstream.Tcp.RetransSegs` 804 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3185, `ns_proxy.Tcp.RetransSegs` 582, `ns_upstream.Tcp.RetransSegs` 1056 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 492 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7107, `ns_proxy.Tcp.RetransSegs` 905, `ns_upstream.Tcp.RetransSegs` 7349 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 437 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3679, `ns_proxy.Tcp.RetransSegs` 1823, `ns_upstream.Tcp.RetransSegs` 5814, `ns_upstream.TcpExt.PruneCalled` 26 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 35 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5230, `ns_proxy.Tcp.RetransSegs` 660, `ns_upstream.Tcp.RetransSegs` 36 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 8, `ns_upstream.Tcp.RetransSegs` 24 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6489, `ns_proxy.Tcp.RetransSegs` 1450, `ns_upstream.Tcp.RetransSegs` 296 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 12, `ns_upstream.Tcp.RetransSegs` 5 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3635, `ns_proxy.Tcp.RetransSegs` 1396, `ns_upstream.Tcp.RetransSegs` 654 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 560, `ns_upstream.Tcp.RetransSegs` 575 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3694 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 21 |
| `singbox_tun_go_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 2 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 71 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 455, `ns_proxy.Tcp.RetransSegs` 4, `ns_upstream.Tcp.RetransSegs` 76 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 725 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4619, `ns_upstream.Tcp.RetransSegs` 49 |
