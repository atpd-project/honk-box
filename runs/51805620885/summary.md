# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.13 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 95.2 | 43.9 | 52.15 | 129.68 | 0.1 | 184437.0 / 2.88 | 29598.2 | 366027.3 / 0.132 | 0.2 | 93475.1 (0.815) | 44.74 |
| `honk_tun_direct` | 38.4 | 43.94 | 95.01 | 54.046 | 159.2 | 122391.5 / 3.51 | 28085.0 | 144944.8 / 0.344 | 108.6 | 67541.8 (0.946) | 66.89 |
| `honk_tun_redirect_direct` | 65.0 | 44.31 | 48.69 | 67.675 | 80.3 | 123277.1 / 2.49 | 19834.2 | 140430.0 / 0.348 | 104.8 | 79965.3 (0.52) | 48.5 |
| `honk_tproxy_direct` | 25.6 | 39.7 | 51.43 | 67.874 | 77.2 | 129097.2 / 2.35 | 20278.9 | 141604.3 / 0.312 | 88.3 | 73526.5 (0.604) | 51.3 |
| `singbox_ebpf_socket_assign_direct` | 150.4 | 65.07 | 116.03 | 68.481 | 81.5 | 119558.1 / 2.99 | 8483.2 | 77140.5 / 0.932 | 158.6 | 36065.9 (1.068) | 104.44 |
| `singbox_tun_go_direct` | 176.6 | 62.51 | 87.43 | 64.095 | 81.5 | 110356.0 / 3.1 | 6368.0 | 92284.8 / 0.325 | 56.8 | 35654.4 (0.802) | 87.43 |
| `singbox_tun_go_pure_direct` | 51.8 | 61.66 | 235.46 | 19.722 | 101.4 | 73434.3 / 2.57 | 8348.2 | 106387.7 / 0.64 | 56.1 | 68026.3 (0.787) | 89.86 |
| `concord_tproxy_direct` | 23.8 | 17.59 | 27.37 | 63.196 | 76.4 | 120270.0 / 2.54 | 11652.1 | 135720.6 / 0.319 | 103.9 | 70208.5 (0.6) | 19.47 |
| `concord_tun_system_direct` | 25.0 | 18.86 | 47.79 | 52.245 | 159.3 | 119829.0 / 3.61 | 19787.5 | 135177.9 / 0.401 | 106.9 | 67470.8 (0.723) | 24.4 |
| `honk_vless_tls` | 92.7 | 49.34 | 64.17 | 24.325 | 137.0 | 85659.4 / 3.39 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 155.4 | 67.28 | 110.74 | 17.218 | 125.7 | 75892.8 / 4.13 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 124.8 | 63.14 | 102.52 | 16.307 | 124.0 | 71692.7 / 4.31 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.1 | 20.99 | 27.07 | 16.962 | 178.7 | 84794.0 / 3.3 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 25.0 | 22.61 | 59.91 | 12.279 | 193.8 | 78879.4 / 3.3 | - | - | - | - | - |
| `honk_vless_vision` | 89.6 | 48.31 | 66.53 | 26.111 | 136.6 | 86072.3 / 3.4 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 152.8 | 66.02 | 115.6 | 16.99 | 135.7 | 75379.4 / 4.1 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 122.7 | 63.42 | 104.86 | 15.894 | 137.4 | 71496.7 / 4.24 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 24.6 | 21.03 | 27.11 | 17.195 | 177.4 | 83858.4 / 3.26 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.2 | 22.41 | 60.14 | 12.57 | 193.9 | 77245.1 / 3.43 | - | - | - | - | - |
| `honk_ss_aead` | 89.9 | 46.14 | 63.84 | 26.782 | 137.4 | 83654.3 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 150.6 | 65.32 | 89.48 | 17.035 | 123.3 | 76172.6 / 4.01 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 121.4 | 61.43 | 80.1 | 16.783 | 120.9 | 72712.8 / 4.18 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.3 | 19.28 | 22.77 | 26.264 | 150.7 | 84360.9 / 3.37 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 24.1 | 20.71 | 58.36 | 17.277 | 183.3 | 77819.6 / 3.34 | - | - | - | - | - |
| `honk_ss_2022` | 91.0 | 46.61 | 69.43 | 29.186 | 135.6 | 83838.6 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 148.8 | 65.92 | 91.27 | 18.584 | 125.2 | 75917.6 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 136.5 | 62.28 | 80.46 | 18.293 | 125.7 | 71992.9 / 4.17 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.8 | 19.13 | 23.33 | 27.366 | 138.0 | 83149.7 / 3.4 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 24.1 | 20.62 | 58.35 | 16.447 | 184.8 | 76924.3 / 3.4 | - | - | - | - | - |
| `honk_snell_v6` | 85.4 | 46.58 | 64.55 | 21.216 | 148.1 | 63168.4 / 4.2 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 138.4 | 65.72 | 86.4 | 14.696 | 176.4 | 58813.5 / 5.23 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 136.8 | 62.42 | 77.57 | 14.062 | 175.6 | 55845.9 / 5.59 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 24.0 | 19.43 | 23.84 | 20.153 | 154.9 | 59734.9 / 4.66 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 24.1 | 20.54 | 57.71 | 13.519 | 182.2 | 55964.2 / 4.88 | - | - | - | - | - |
| `honk_hy2` | 103.9 | 48.23 | 83.89 | 6.059 | 118.7 | 75079.1 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 152.0 | 68.97 | 112.04 | 3.512 | 127.3 | 67606.2 / 3.84 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 151.0 | 66.12 | 101.61 | 3.374 | 127.1 | 64831.6 / 4.02 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.9 | 22.0 | 44.35 | 3.221 | 119.2 | 74074.0 / 3.3 | - | - | - | - | - |
| `concord_tun_system_hy2` | 26.0 | 23.33 | 79.47 | 2.921 | 130.5 | 65207.0 / 3.67 | - | - | - | - | - |
| `honk_trojan` | 87.7 | 48.64 | 60.7 | 25.674 | 136.9 | 85126.4 / 3.43 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 138.0 | 66.47 | 110.13 | 17.475 | 122.7 | 76666.3 / 4.08 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 122.2 | 61.97 | 100.44 | 16.892 | 123.5 | 72731.2 / 4.23 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.2 | 21.06 | 26.79 | 18.056 | 179.0 | 85518.2 / 3.26 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.7 | 22.18 | 59.46 | 12.837 | 194.3 | 79046.3 / 3.29 | - | - | - | - | - |
| `honk_vmess` | 84.7 | 46.92 | 62.71 | 19.859 | 144.0 | 80701.1 / 3.3 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 149.2 | 65.78 | 106.95 | 16.114 | 117.2 | 74600.1 / 4.01 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 121.4 | 61.49 | 95.67 | 16.103 | 118.8 | 71360.6 / 4.21 | - | - | - | - | - |
| `honk_anytls` | 87.2 | 48.97 | 69.59 | 20.702 | 138.9 | 86515.9 / 3.25 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 137.1 | 66.59 | 95.78 | 18.338 | 142.9 | 70341.8 / 4.33 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 124.5 | 63.41 | 85.91 | 17.163 | 144.7 | 66814.7 / 4.58 | - | - | - | - | - |
| `honk_tuic` | 86.0 | 48.0 | 86.09 | 4.99 | 109.9 | 77868.1 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 150.0 | 67.88 | 112.8 | 3.591 | 127.8 | 67400.3 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 134.5 | 64.69 | 99.94 | 3.537 | 128.7 | 64655.8 / 4.01 | - | - | - | - | - |
| `honk_naive` | 87.3 | 46.08 | 61.13 | 13.339 | 133.5 | 88189.2 / 2.73 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 100.6 | 48.58 | 57.37 | 14.452 | 158.5 | 85201.7 / 3.16 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 100.4 | 48.9 | 137.57 | 4.459 | 71.5 | 74197.7 / 3.56 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 129.68G / 184.4k / 52.1M | 68.48G / 119.6k / 116.0M | 64.09G / 110.4k / 87.4M | 63.20G / 120.3k / 27.4M | 52.24G / 119.8k / 47.8M |
| **VLESS+TLS** | 24.32G / 85.7k / 64.2M | 17.22G / 75.9k / 110.7M | 16.31G / 71.7k / 102.5M | 16.96G / 84.8k / 27.1M | 12.28G / 78.9k / 59.9M |
| **VLESS+Vision** | 26.11G / 86.1k / 66.5M | 16.99G / 75.4k / 115.6M | 15.89G / 71.5k / 104.9M | 17.20G / 83.9k / 27.1M | 12.57G / 77.2k / 60.1M |
| **SS AEAD** | 26.78G / 83.7k / 63.8M | 17.04G / 76.2k / 89.5M | 16.78G / 72.7k / 80.1M | 26.26G / 84.4k / 22.8M | 17.28G / 77.8k / 58.4M |
| **SS-2022** | 29.19G / 83.8k / 69.4M | 18.58G / 75.9k / 91.3M | 18.29G / 72.0k / 80.5M | 27.37G / 83.1k / 23.3M | 16.45G / 76.9k / 58.4M |
| **Snell v6** | 21.22G / 63.2k / 64.5M | 14.70G / 58.8k / 86.4M | 14.06G / 55.8k / 77.6M | 20.15G / 59.7k / 23.8M | 13.52G / 56.0k / 57.7M |
| **Hysteria2** | 6.06G / 75.1k / 83.9M | 3.51G / 67.6k / 112.0M | 3.37G / 64.8k / 101.6M | 3.22G / 74.1k / 44.4M | 2.92G / 65.2k / 79.5M |
| **Trojan+TLS** | 25.67G / 85.1k / 60.7M | 17.48G / 76.7k / 110.1M | 16.89G / 72.7k / 100.4M | 18.06G / 85.5k / 26.8M | 12.84G / 79.0k / 59.5M |
| **VMess** | 19.86G / 80.7k / 62.7M | 16.11G / 74.6k / 107.0M | 16.10G / 71.4k / 95.7M | - | - |
| **AnyTLS** | 20.70G / 86.5k / 69.6M | 18.34G / 70.3k / 95.8M | 17.16G / 66.8k / 85.9M | - | - |
| **TUIC** | 4.99G / 77.9k / 86.1M | 3.59G / 67.4k / 112.8M | 3.54G / 64.7k / 99.9M | - | - |
| **Naive** | 13.34G / 88.2k / 61.1M | - | - | - | - |
| **TrustTunnel H2** | 14.45G / 85.2k / 57.4M | - | - | - | - |
| **TrustTunnel H3** | 4.46G / 74.2k / 137.6M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +89.4% (honk better) | +54.3% (honk better) | -55.1% (honk better) |
| Direct (honk eBPF vs honk TUN) | +139.9% (honk better) | +50.7% (honk better) | -45.1% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +7.4% (honk better) | +7.3% (honk better) | +87.9% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -15.7% (sing-box better) | +10.9% (honk better) | +8.7% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +5.6% (honk better) | +11.7% (honk better) | -44.3% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +174.0% (honk better) | +66.7% (honk better) | -59.6% (honk better) |
| Direct (honk TUN vs concord TUN system) | +3.4% (honk better) | +2.1% (honk better) | +98.8% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +102.3% (honk better) | +67.1% (honk better) | -40.4% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +41.3% (honk better) | +12.9% (honk better) | -42.1% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +49.2% (honk better) | +19.5% (honk better) | -37.4% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +53.7% (honk better) | +14.2% (honk better) | -42.4% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +64.3% (honk better) | +20.4% (honk better) | -36.6% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +57.2% (honk better) | +9.8% (honk better) | -28.7% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +59.6% (honk better) | +15.0% (honk better) | -20.3% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +57.0% (honk better) | +10.4% (honk better) | -23.9% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +59.5% (honk better) | +16.5% (honk better) | -13.7% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +44.4% (honk better) | +7.4% (honk better) | -25.3% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +50.9% (honk better) | +13.1% (honk better) | -16.8% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +72.5% (honk better) | +11.1% (honk better) | -25.1% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +79.6% (honk better) | +15.8% (honk better) | -17.4% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +105.2% (honk better) | +53.4% (honk better) | +90.5% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +148.2% (honk better) | +53.9% (honk better) | +9.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +43.4% (honk better) | +1.0% (honk better) | +137.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +98.1% (honk better) | +8.6% (honk better) | +7.1% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +51.9% (honk better) | +2.6% (honk better) | +145.4% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +107.7% (honk better) | +11.4% (honk better) | +10.6% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +2.0% (honk better) | -0.8% (concord better) | +180.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +55.0% (honk better) | +7.5% (honk better) | +9.4% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | +6.7% (honk better) | +0.8% (honk better) | +197.6% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +77.5% (honk better) | +9.0% (honk better) | +19.0% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +5.3% (honk better) | +5.7% (honk better) | +170.8% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +56.9% (honk better) | +12.9% (honk better) | +11.9% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +88.1% (honk better) | +1.4% (honk better) | +89.2% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +107.4% (honk better) | +15.1% (honk better) | +5.6% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 163
  bar [129.68, 54.046, 67.675, 67.874, 68.481, 64.095, 19.722, 63.196, 52.245, 24.325, 17.218, 16.307, 16.962, 12.279, 26.111, 16.99, 15.894, 17.195, 12.57, 26.782, 17.035, 16.783, 26.264, 17.277, 29.186, 18.584, 18.293, 27.366, 16.447, 21.216, 14.696, 14.062, 20.153, 13.519, 6.059, 3.512, 3.374, 3.221, 2.921, 25.674, 17.475, 16.892, 18.056, 12.837, 19.859, 16.114, 16.103, 20.702, 18.338, 17.163, 4.99, 3.591, 3.537, 13.339, 14.452, 4.459]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 294
  bar [52.15, 95.01, 48.69, 51.43, 116.03, 87.43, 235.46, 27.37, 47.79, 64.17, 110.74, 102.52, 27.07, 59.91, 66.53, 115.6, 104.86, 27.11, 60.14, 63.84, 89.48, 80.1, 22.77, 58.36, 69.43, 91.27, 80.46, 23.33, 58.35, 64.55, 86.4, 77.57, 23.84, 57.71, 83.89, 112.04, 101.61, 44.35, 79.47, 60.7, 110.13, 100.44, 26.79, 59.46, 62.71, 106.95, 95.67, 69.59, 95.78, 85.91, 86.09, 112.8, 99.94, 61.13, 57.37, 137.57]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 221324
  bar [184437.0, 122391.5, 123277.1, 129097.2, 119558.1, 110356.0, 73434.3, 120270.0, 119829.0, 85659.4, 75892.8, 71692.7, 84794.0, 78879.4, 86072.3, 75379.4, 71496.7, 83858.4, 77245.1, 83654.3, 76172.6, 72712.8, 84360.9, 77819.6, 83838.6, 75917.6, 71992.9, 83149.7, 76924.3, 63168.4, 58813.5, 55845.9, 59734.9, 55964.2, 75079.1, 67606.2, 64831.6, 74074.0, 65207.0, 85126.4, 76666.3, 72731.2, 85518.2, 79046.3, 80701.1, 74600.1, 71360.6, 86515.9, 70341.8, 66814.7, 77868.1, 67400.3, 64655.8, 88189.2, 85201.7, 74197.7]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 23593 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 765 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 797, `ns_proxy.Tcp.RetransSegs` 238 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1426, `ns_proxy.Tcp.RetransSegs` 24395, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 47, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16654, `ns_proxy.Tcp.RetransSegs` 23258, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 176 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 826, `ns_proxy.Tcp.RetransSegs` 11774 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1520, `ns_proxy.Tcp.RetransSegs` 32080, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 495 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1878 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 303, `ns_proxy.Tcp.RetransSegs` 38 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1226, `ns_proxy.Tcp.RetransSegs` 35244 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 68 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5632, `ns_proxy.Tcp.RetransSegs` 1074, `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 239 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7197, `ns_proxy.Tcp.RetransSegs` 2131, `ns_upstream.Tcp.RetransSegs` 5562, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 484 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4390, `ns_proxy.Tcp.RetransSegs` 1760, `ns_upstream.Tcp.RetransSegs` 4032, `ns_upstream.TcpExt.PruneCalled` 12 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4102, `ns_proxy.Tcp.RetransSegs` 157, `ns_upstream.Tcp.RetransSegs` 38 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2650, `ns_proxy.Tcp.RetransSegs` 68, `ns_upstream.Tcp.RetransSegs` 36 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5517, `ns_proxy.Tcp.RetransSegs` 1370, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 457 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7636, `ns_proxy.Tcp.RetransSegs` 1505, `ns_upstream.Tcp.RetransSegs` 5541, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 174 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2683, `ns_proxy.Tcp.RetransSegs` 2264, `ns_upstream.Tcp.RetransSegs` 4581, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2997, `ns_proxy.Tcp.RetransSegs` 228, `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1931, `ns_proxy.Tcp.RetransSegs` 77, `ns_upstream.Tcp.RetransSegs` 33 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 11 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5310, `ns_proxy.Tcp.RetransSegs` 972, `ns_upstream.Tcp.RetransSegs` 19 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 184 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3078, `ns_proxy.Tcp.RetransSegs` 1917, `ns_upstream.Tcp.RetransSegs` 5921 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3, `ns_upstream.Tcp.RetransSegs` 331 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1868, `ns_proxy.Tcp.RetransSegs` 1010, `ns_upstream.Tcp.RetransSegs` 4323, `ns_upstream.TcpExt.PruneCalled` 12 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5196, `ns_proxy.Tcp.RetransSegs` 654, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5155, `ns_proxy.Tcp.RetransSegs` 71, `ns_upstream.Tcp.RetransSegs` 52 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5727, `ns_proxy.Tcp.RetransSegs` 964, `ns_upstream.Tcp.RetransSegs` 40 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 137 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6775, `ns_proxy.Tcp.RetransSegs` 2867, `ns_upstream.Tcp.RetransSegs` 3459 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 42, `ns_upstream.Tcp.RetransSegs` 182 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3498, `ns_proxy.Tcp.RetransSegs` 1226, `ns_upstream.Tcp.RetransSegs` 3074, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 14, `ns_upstream.Tcp.RetransSegs` 48 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6012, `ns_proxy.Tcp.RetransSegs` 1211, `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4785, `ns_proxy.Tcp.RetransSegs` 82, `ns_upstream.Tcp.RetransSegs` 45 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 46 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4780, `ns_proxy.Tcp.RetransSegs` 959, `ns_upstream.Tcp.RetransSegs` 5 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6326, `ns_proxy.Tcp.RetransSegs` 357, `ns_upstream.Tcp.RetransSegs` 50 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 27, `ns_upstream.Tcp.RetransSegs` 3 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3952, `ns_proxy.Tcp.RetransSegs` 687, `ns_upstream.Tcp.RetransSegs` 37 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 9 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5455, `ns_proxy.Tcp.RetransSegs` 786, `ns_upstream.Tcp.RetransSegs` 15 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 630 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3181, `ns_proxy.Tcp.RetransSegs` 165, `ns_upstream.Tcp.RetransSegs` 33 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 257, `ns_upstream.Tcp.RetransSegs` 11 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3851 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 25 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 444, `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1672 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 114, `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 61 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5398, `ns_proxy.Tcp.RetransSegs` 1377, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 322 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6149, `ns_proxy.Tcp.RetransSegs` 3179, `ns_upstream.Tcp.RetransSegs` 5013, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 439 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3142, `ns_proxy.Tcp.RetransSegs` 1580, `ns_upstream.Tcp.RetransSegs` 3226, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4317, `ns_proxy.Tcp.RetransSegs` 176, `ns_upstream.Tcp.RetransSegs` 127 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4438, `ns_proxy.Tcp.RetransSegs` 89, `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 447 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2930, `ns_proxy.Tcp.RetransSegs` 372, `ns_upstream.Tcp.RetransSegs` 856 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 342 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6720, `ns_proxy.Tcp.RetransSegs` 1155, `ns_upstream.Tcp.RetransSegs` 6569, `ns_upstream.TcpExt.PruneCalled` 12 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 418 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3086, `ns_proxy.Tcp.RetransSegs` 903, `ns_upstream.Tcp.RetransSegs` 6823 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4756, `ns_proxy.Tcp.RetransSegs` 653, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 17 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7363, `ns_proxy.Tcp.RetransSegs` 1935, `ns_upstream.Tcp.RetransSegs` 148 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2877, `ns_proxy.Tcp.RetransSegs` 1303, `ns_upstream.Tcp.RetransSegs` 188 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 180, `ns_upstream.Tcp.RetransSegs` 109 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3704 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 5, `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 326, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 721 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3926, `ns_upstream.Tcp.RetransSegs` 17, `ns_upstream.TcpExt.PruneCalled` 1 |
