# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `47.59 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 83.3 | 52.2 | 52.73 | 127.75 | 0.2 | 189771.0 / 2.74 | 27176.9 | 405991.4 / 0.106 | 0.1 | 85535.2 (0.804) | 44.19 |
| `honk_tun_direct` | 37.5 | 39.14 | 76.95 | 55.478 | 158.4 | 124999.1 / 3.51 | 30594.3 | 149622.7 / 0.341 | 107.1 | 70041.0 (0.966) | 52.59 |
| `honk_tun_redirect_direct` | 65.6 | 43.08 | 46.34 | 64.16 | 74.6 | 127296.7 / 2.41 | 20554.8 | 143087.2 / 0.364 | 103.4 | 80279.2 (0.489) | 46.34 |
| `honk_tproxy_direct` | 23.7 | 38.91 | 47.99 | 64.449 | 73.9 | 134273.7 / 2.22 | 21352.5 | 144501.2 / 0.3 | 87.4 | 75786.4 (0.631) | 47.92 |
| `singbox_ebpf_socket_assign_direct` | 147.4 | 65.42 | 116.61 | 68.674 | 81.8 | 122627.6 / 2.88 | 8674.4 | 79120.2 / 0.895 | 157.6 | 36570.0 (1.07) | 104.64 |
| `singbox_tun_go_direct` | 173.6 | 61.59 | 85.47 | 66.952 | 80.9 | 114338.9 / 3.01 | 6152.5 | 94613.5 / 0.491 | 56.5 | 36391.6 (0.786) | 85.47 |
| `singbox_tun_go_pure_direct` | 51.5 | 62.22 | 236.7 | 19.878 | 101.4 | 76565.3 / 2.45 | 8539.5 | 109138.6 / 0.27 | 55.8 | 67810.4 (0.854) | 90.7 |
| `concord_tproxy_direct` | 23.2 | 17.84 | 19.61 | 67.222 | 77.7 | 125662.2 / 2.42 | 11414.4 | 139252.2 / 0.316 | 104.9 | 72130.2 (0.568) | 19.61 |
| `concord_tun_system_direct` | 23.8 | 18.87 | 47.98 | 53.581 | 157.1 | 122980.1 / 3.47 | 20365.6 | 139629.2 / 0.377 | 106.5 | 66669.4 (0.756) | 25.11 |
| `honk_vless_tls` | 83.4 | 54.93 | 63.7 | 29.679 | 136.0 | 89404.8 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 147.0 | 66.5 | 107.06 | 18.497 | 123.5 | 79647.6 / 3.93 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 120.2 | 62.81 | 99.44 | 17.778 | 125.3 | 75823.0 / 4.05 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.5 | 21.2 | 26.5 | 18.88 | 180.7 | 88593.9 / 3.05 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 23.9 | 22.23 | 59.66 | 14.054 | 194.5 | 82093.8 / 3.18 | - | - | - | - | - |
| `honk_vless_vision` | 85.9 | 57.27 | 61.91 | 31.608 | 136.4 | 90301.7 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 132.9 | 66.55 | 110.06 | 18.301 | 136.2 | 79681.7 / 3.87 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 146.2 | 63.14 | 100.28 | 17.359 | 137.9 | 74569.1 / 4.13 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.6 | 21.07 | 27.47 | 18.407 | 179.5 | 86789.3 / 3.14 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.7 | 22.25 | 59.94 | 13.638 | 194.9 | 79891.6 / 3.25 | - | - | - | - | - |
| `honk_ss_aead` | 82.2 | 57.66 | 59.03 | 30.242 | 136.9 | 86524.0 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 146.3 | 65.83 | 89.23 | 17.623 | 124.6 | 78790.3 / 3.81 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 134.9 | 61.51 | 79.25 | 17.06 | 123.2 | 74728.9 / 4.07 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.9 | 19.16 | 22.39 | 28.327 | 150.3 | 86001.9 / 3.25 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 24.4 | 20.48 | 58.03 | 17.969 | 180.7 | 79308.5 / 3.27 | - | - | - | - | - |
| `honk_ss_2022` | 76.5 | 57.25 | 67.74 | 29.21 | 134.1 | 85877.9 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 149.2 | 65.35 | 90.52 | 19.725 | 124.7 | 77885.1 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 134.8 | 62.09 | 79.71 | 18.802 | 125.1 | 73927.9 / 4.06 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.2 | 19.29 | 23.23 | 30.182 | 138.6 | 86112.4 / 3.27 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 24.0 | 20.78 | 58.33 | 17.317 | 184.4 | 79240.8 / 3.29 | - | - | - | - | - |
| `honk_snell_v6` | 84.4 | 67.86 | 67.86 | 22.013 | 146.5 | 64646.4 / 4.15 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 136.5 | 66.27 | 86.12 | 15.346 | 177.9 | 59871.5 / 5.13 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 133.5 | 62.49 | 77.9 | 14.888 | 177.8 | 57524.8 / 5.49 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.1 | 18.88 | 23.18 | 21.495 | 156.0 | 62498.5 / 4.41 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.6 | 20.45 | 57.98 | 14.669 | 182.3 | 58485.6 / 4.67 | - | - | - | - | - |
| `honk_hy2` | 83.3 | 59.47 | 81.66 | 6.401 | 117.8 | 79613.4 / 3.15 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 149.0 | 68.77 | 114.15 | 3.729 | 128.2 | 69563.5 / 3.75 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 133.6 | 66.09 | 104.5 | 3.696 | 128.9 | 67252.7 / 3.82 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.6 | 22.2 | 44.28 | 3.515 | 118.2 | 77689.3 / 3.16 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.7 | 22.93 | 78.36 | 3.176 | 130.1 | 68687.2 / 3.45 | - | - | - | - | - |
| `honk_trojan` | 82.8 | 66.39 | 66.84 | 27.555 | 135.8 | 87961.5 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 151.1 | 66.08 | 111.55 | 17.301 | 123.1 | 77782.3 / 3.97 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 121.8 | 62.82 | 104.91 | 16.604 | 125.4 | 73079.7 / 4.24 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.6 | 20.95 | 26.46 | 16.895 | 178.9 | 85499.9 / 3.24 | - | - | - | - | - |
| `concord_tun_system_trojan` | 25.4 | 22.13 | 59.53 | 12.104 | 193.4 | 78990.8 / 3.33 | - | - | - | - | - |
| `honk_vmess` | 89.3 | 58.79 | 65.16 | 18.381 | 141.2 | 79176.1 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 156.0 | 65.61 | 105.1 | 15.803 | 118.7 | 74876.7 / 4.04 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 120.7 | 62.02 | 96.33 | 15.166 | 119.0 | 71504.2 / 4.2 | - | - | - | - | - |
| `honk_anytls` | 91.6 | 60.47 | 72.44 | 18.979 | 138.2 | 86359.9 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 142.2 | 66.48 | 95.07 | 17.46 | 140.9 | 70963.1 / 4.29 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 151.6 | 61.97 | 84.63 | 16.955 | 144.3 | 67909.8 / 4.57 | - | - | - | - | - |
| `honk_tuic` | 84.4 | 62.16 | 84.1 | 4.984 | 111.2 | 78158.1 / 3.18 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 138.2 | 67.58 | 112.22 | 3.647 | 128.4 | 67645.6 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 123.4 | 65.1 | 100.64 | 3.576 | 128.4 | 65843.9 / 3.95 | - | - | - | - | - |
| `honk_naive` | 100.2 | 64.42 | 65.79 | 13.587 | 135.2 | 89016.5 / 2.69 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 91.3 | 55.56 | 58.09 | 14.602 | 158.9 | 86083.8 / 3.12 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 80.8 | 61.3 | 138.53 | 4.577 | 71.6 | 76048.6 / 3.6 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 127.75G / 189.8k / 52.7M | 68.67G / 122.6k / 116.6M | 66.95G / 114.3k / 85.5M | 67.22G / 125.7k / 19.6M | 53.58G / 123.0k / 48.0M |
| **VLESS+TLS** | 29.68G / 89.4k / 63.7M | 18.50G / 79.6k / 107.1M | 17.78G / 75.8k / 99.4M | 18.88G / 88.6k / 26.5M | 14.05G / 82.1k / 59.7M |
| **VLESS+Vision** | 31.61G / 90.3k / 61.9M | 18.30G / 79.7k / 110.1M | 17.36G / 74.6k / 100.3M | 18.41G / 86.8k / 27.5M | 13.64G / 79.9k / 59.9M |
| **SS AEAD** | 30.24G / 86.5k / 59.0M | 17.62G / 78.8k / 89.2M | 17.06G / 74.7k / 79.2M | 28.33G / 86.0k / 22.4M | 17.97G / 79.3k / 58.0M |
| **SS-2022** | 29.21G / 85.9k / 67.7M | 19.73G / 77.9k / 90.5M | 18.80G / 73.9k / 79.7M | 30.18G / 86.1k / 23.2M | 17.32G / 79.2k / 58.3M |
| **Snell v6** | 22.01G / 64.6k / 67.9M | 15.35G / 59.9k / 86.1M | 14.89G / 57.5k / 77.9M | 21.50G / 62.5k / 23.2M | 14.67G / 58.5k / 58.0M |
| **Hysteria2** | 6.40G / 79.6k / 81.7M | 3.73G / 69.6k / 114.2M | 3.70G / 67.3k / 104.5M | 3.52G / 77.7k / 44.3M | 3.18G / 68.7k / 78.4M |
| **Trojan+TLS** | 27.55G / 88.0k / 66.8M | 17.30G / 77.8k / 111.5M | 16.60G / 73.1k / 104.9M | 16.89G / 85.5k / 26.5M | 12.10G / 79.0k / 59.5M |
| **VMess** | 18.38G / 79.2k / 65.2M | 15.80G / 74.9k / 105.1M | 15.17G / 71.5k / 96.3M | - | - |
| **AnyTLS** | 18.98G / 86.4k / 72.4M | 17.46G / 71.0k / 95.1M | 16.95G / 67.9k / 84.6M | - | - |
| **TUIC** | 4.98G / 78.2k / 84.1M | 3.65G / 67.6k / 112.2M | 3.58G / 65.8k / 100.6M | - | - |
| **Naive** | 13.59G / 89.0k / 65.8M | - | - | - | - |
| **TrustTunnel H2** | 14.60G / 86.1k / 58.1M | - | - | - | - |
| **TrustTunnel H3** | 4.58G / 76.0k / 138.5M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +86.0% (honk better) | +54.8% (honk better) | -54.8% (honk better) |
| Direct (honk eBPF vs honk TUN) | +130.3% (honk better) | +51.8% (honk better) | -31.5% (honk better) |
| Direct (honk TProxy vs concord TProxy) | -4.1% (concord better) | +6.9% (honk better) | +144.7% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -17.1% (sing-box better) | +9.3% (honk better) | -10.0% (honk better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | -4.2% (sing-box better) | +11.3% (honk better) | -45.8% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +179.1% (honk better) | +63.3% (honk better) | -67.5% (honk better) |
| Direct (honk TUN vs concord TUN system) | +3.5% (honk better) | +1.6% (honk better) | +60.4% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +90.8% (honk better) | +66.0% (honk better) | -38.3% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +60.5% (honk better) | +12.3% (honk better) | -40.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +66.9% (honk better) | +17.9% (honk better) | -35.9% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +72.7% (honk better) | +13.3% (honk better) | -43.7% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +82.1% (honk better) | +21.1% (honk better) | -38.3% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +71.6% (honk better) | +9.8% (honk better) | -33.8% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +77.3% (honk better) | +15.8% (honk better) | -25.5% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +48.1% (honk better) | +10.3% (honk better) | -25.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +55.4% (honk better) | +16.2% (honk better) | -15.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +43.4% (honk better) | +8.0% (honk better) | -21.2% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +47.9% (honk better) | +12.4% (honk better) | -12.9% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +71.7% (honk better) | +14.4% (honk better) | -28.5% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +73.2% (honk better) | +18.4% (honk better) | -21.9% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +90.0% (honk better) | +51.0% (honk better) | +168.9% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +138.4% (honk better) | +54.3% (honk better) | +9.9% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +57.2% (honk better) | +0.9% (honk better) | +140.4% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +111.2% (honk better) | +8.9% (honk better) | +6.8% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +71.7% (honk better) | +4.0% (honk better) | +125.4% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +131.8% (honk better) | +13.0% (honk better) | +3.3% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +6.8% (honk better) | +0.6% (honk better) | +163.6% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +68.3% (honk better) | +9.1% (honk better) | +1.7% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -3.2% (concord better) | -0.3% (concord better) | +191.6% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +68.7% (honk better) | +8.4% (honk better) | +16.1% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +2.4% (honk better) | +3.4% (honk better) | +192.8% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +50.1% (honk better) | +10.5% (honk better) | +17.0% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +82.1% (honk better) | +2.5% (honk better) | +84.4% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +101.5% (honk better) | +15.9% (honk better) | +4.2% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 160
  bar [127.75, 55.478, 64.16, 64.449, 68.674, 66.952, 19.878, 67.222, 53.581, 29.679, 18.497, 17.778, 18.88, 14.054, 31.608, 18.301, 17.359, 18.407, 13.638, 30.242, 17.623, 17.06, 28.327, 17.969, 29.21, 19.725, 18.802, 30.182, 17.317, 22.013, 15.346, 14.888, 21.495, 14.669, 6.401, 3.729, 3.696, 3.515, 3.176, 27.555, 17.301, 16.604, 16.895, 12.104, 18.381, 15.803, 15.166, 18.979, 17.46, 16.955, 4.984, 3.647, 3.576, 13.587, 14.602, 4.577]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 295
  bar [52.73, 76.95, 46.34, 47.99, 116.61, 85.47, 236.7, 19.61, 47.98, 63.7, 107.06, 99.44, 26.5, 59.66, 61.91, 110.06, 100.28, 27.47, 59.94, 59.03, 89.23, 79.25, 22.39, 58.03, 67.74, 90.52, 79.71, 23.23, 58.33, 67.86, 86.12, 77.9, 23.18, 57.98, 81.66, 114.15, 104.5, 44.28, 78.36, 66.84, 111.55, 104.91, 26.46, 59.53, 65.16, 105.1, 96.33, 72.44, 95.07, 84.63, 84.1, 112.22, 100.64, 65.79, 58.09, 138.53]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 227725
  bar [189771.0, 124999.1, 127296.7, 134273.7, 122627.6, 114338.9, 76565.3, 125662.2, 122980.1, 89404.8, 79647.6, 75823.0, 88593.9, 82093.8, 90301.7, 79681.7, 74569.1, 86789.3, 79891.6, 86524.0, 78790.3, 74728.9, 86001.9, 79308.5, 85877.9, 77885.1, 73927.9, 86112.4, 79240.8, 64646.4, 59871.5, 57524.8, 62498.5, 58485.6, 79613.4, 69563.5, 67252.7, 77689.3, 68687.2, 87961.5, 77782.3, 73079.7, 85499.9, 78990.8, 79176.1, 74876.7, 71504.2, 86359.9, 70963.1, 67909.8, 78158.1, 67645.6, 65843.9, 89016.5, 86083.8, 76048.6]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 59 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 102 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 45, `ns_proxy.Tcp.RetransSegs` 5 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1045, `ns_proxy.Tcp.RetransSegs` 43252, `ns_upstream.TcpExt.PruneCalled` 3 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 46 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 806, `ns_proxy.Tcp.RetransSegs` 30074, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1123, `ns_proxy.Tcp.RetransSegs` 555 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 789, `ns_proxy.Tcp.RetransSegs` 3770 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 917, `ns_proxy.Tcp.RetransSegs` 35384, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 64 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2077 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1199 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13244, `ns_proxy.Tcp.RetransSegs` 34429 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2482 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5, `ns_proxy.Tcp.RetransSegs` 11 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5545, `ns_proxy.Tcp.RetransSegs` 1331, `ns_upstream.Tcp.RetransSegs` 30 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 405 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6771, `ns_proxy.Tcp.RetransSegs` 1343, `ns_upstream.Tcp.RetransSegs` 5450 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 405 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2600, `ns_proxy.Tcp.RetransSegs` 1079, `ns_upstream.Tcp.RetransSegs` 5753 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4530, `ns_proxy.Tcp.RetransSegs` 180, `ns_upstream.Tcp.RetransSegs` 34 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 7 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4485, `ns_proxy.Tcp.RetransSegs` 42, `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 37 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5780, `ns_proxy.Tcp.RetransSegs` 1525, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 18, `ns_upstream.Tcp.RetransSegs` 284 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7308, `ns_proxy.Tcp.RetransSegs` 2172, `ns_upstream.Tcp.RetransSegs` 5574, `ns_upstream.TcpExt.PruneCalled` 23 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 182 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2986, `ns_proxy.Tcp.RetransSegs` 1838, `ns_upstream.Tcp.RetransSegs` 5531, `ns_upstream.TcpExt.PruneCalled` 12 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3118, `ns_proxy.Tcp.RetransSegs` 182, `ns_upstream.Tcp.RetransSegs` 70 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3911, `ns_proxy.Tcp.RetransSegs` 69, `ns_upstream.Tcp.RetransSegs` 65 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7552, `ns_proxy.Tcp.RetransSegs` 1136, `ns_upstream.Tcp.RetransSegs` 21 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 135 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3234, `ns_proxy.Tcp.RetransSegs` 1826, `ns_upstream.Tcp.RetransSegs` 6825 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 266 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2029, `ns_proxy.Tcp.RetransSegs` 1066, `ns_upstream.Tcp.RetransSegs` 4212 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 52 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4768, `ns_proxy.Tcp.RetransSegs` 752, `ns_upstream.Tcp.RetransSegs` 23 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 721, `ns_upstream.Tcp.RetransSegs` 45 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6195, `ns_proxy.Tcp.RetransSegs` 69, `ns_upstream.Tcp.RetransSegs` 72 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5965, `ns_proxy.Tcp.RetransSegs` 1551, `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 285 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6651, `ns_proxy.Tcp.RetransSegs` 2270, `ns_upstream.Tcp.RetransSegs` 3838, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 127 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3483, `ns_proxy.Tcp.RetransSegs` 3053, `ns_upstream.Tcp.RetransSegs` 2630, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6384, `ns_proxy.Tcp.RetransSegs` 893, `ns_upstream.Tcp.RetransSegs` 36 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4766, `ns_proxy.Tcp.RetransSegs` 87, `ns_upstream.Tcp.RetransSegs` 65 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 23 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4999, `ns_proxy.Tcp.RetransSegs` 665, `ns_upstream.Tcp.RetransSegs` 5 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5913, `ns_proxy.Tcp.RetransSegs` 266, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 42, `ns_upstream.Tcp.RetransSegs` 7 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3503, `ns_proxy.Tcp.RetransSegs` 305, `ns_upstream.Tcp.RetransSegs` 56 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 14 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5786, `ns_proxy.Tcp.RetransSegs` 769, `ns_upstream.Tcp.RetransSegs` 24 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 24 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6300, `ns_proxy.Tcp.RetransSegs` 152, `ns_upstream.Tcp.RetransSegs` 77 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 240, `ns_upstream.Tcp.RetransSegs` 13 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3816 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 126 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 384, `ns_upstream.Tcp.RetransSegs` 17 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1572 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 942, `ns_upstream.Tcp.RetransSegs` 8 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5540, `ns_proxy.Tcp.RetransSegs` 1271, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 418 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7437, `ns_proxy.Tcp.RetransSegs` 1151, `ns_upstream.Tcp.RetransSegs` 5944 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 105, `ns_upstream.Tcp.RetransSegs` 446 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2787, `ns_proxy.Tcp.RetransSegs` 1166, `ns_upstream.Tcp.RetransSegs` 5765 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 35, `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4337, `ns_proxy.Tcp.RetransSegs` 171, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 180 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3033, `ns_proxy.Tcp.RetransSegs` 80, `ns_upstream.Tcp.RetransSegs` 48 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1012 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3155, `ns_proxy.Tcp.RetransSegs` 543, `ns_upstream.Tcp.RetransSegs` 320, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 480 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7091, `ns_proxy.Tcp.RetransSegs` 1441, `ns_upstream.Tcp.RetransSegs` 6785, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 308 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3258, `ns_proxy.Tcp.RetransSegs` 1122, `ns_upstream.Tcp.RetransSegs` 4561 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5006, `ns_proxy.Tcp.RetransSegs` 848, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 100, `ns_upstream.Tcp.RetransSegs` 3 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6089, `ns_proxy.Tcp.RetransSegs` 1341, `ns_upstream.Tcp.RetransSegs` 179 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2587, `ns_proxy.Tcp.RetransSegs` 3145, `ns_upstream.Tcp.RetransSegs` 219 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 427, `ns_upstream.Tcp.RetransSegs` 351 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3622 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 46 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 4 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 301, `ns_upstream.Tcp.RetransSegs` 39 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 756 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4846, `ns_upstream.Tcp.RetransSegs` 24 |
