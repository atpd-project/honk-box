# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.11 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 86.8 | 44.04 | 50.29 | 128.98 | 0.2 | 187797.3 / 2.97 | 23670.2 | 357544.1 / 0.12 | 0.2 | 92902.0 (0.825) | 45.0 |
| `honk_tun_direct` | 37.2 | 43.24 | 98.82 | 52.489 | 156.9 | 123937.1 / 3.44 | 29272.1 | 145028.6 / 0.335 | 106.8 | 67938.6 (1.008) | 73.87 |
| `honk_tun_redirect_direct` | 66.1 | 43.93 | 49.28 | 64.885 | 79.2 | 124475.1 / 2.46 | 20078.5 | 138048.8 / 0.38 | 105.4 | 79874.5 (0.494) | 49.28 |
| `honk_tproxy_direct` | 24.8 | 39.65 | 51.01 | 63.308 | 73.1 | 130249.3 / 2.33 | 21962.9 | 138478.2 / 0.322 | 87.6 | 72071.8 (0.723) | 50.17 |
| `singbox_ebpf_socket_assign_direct` | 147.1 | 65.46 | 114.14 | 66.905 | 81.1 | 120777.7 / 2.83 | 8151.5 | 78666.7 / 0.862 | 157.5 | 36743.8 (1.11) | 104.35 |
| `singbox_tun_go_direct` | 161.9 | 61.7 | 87.11 | 63.984 | 82.3 | 112252.9 / 3.06 | 6408.9 | 93340.8 / 0.328 | 56.6 | 36140.9 (0.806) | 87.11 |
| `singbox_tun_go_pure_direct` | 51.6 | 62.16 | 236.93 | 19.378 | 101.3 | 75312.7 / 2.49 | 8509.3 | 107561.8 / 0.276 | 56.0 | 67197.2 (0.813) | 90.39 |
| `concord_tproxy_direct` | 23.2 | 17.36 | 26.76 | 62.777 | 76.3 | 122703.4 / 2.51 | 11641.5 | 136575.6 / 0.33 | 103.7 | 71146.7 (0.578) | 18.87 |
| `concord_tun_system_direct` | 24.3 | 18.82 | 47.87 | 51.68 | 157.5 | 119660.9 / 3.46 | 19857.9 | 135377.6 / 0.403 | 105.1 | 68181.5 (0.674) | 25.04 |
| `honk_vless_tls` | 87.5 | 48.11 | 62.34 | 27.433 | 136.4 | 87251.3 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 151.7 | 66.12 | 110.5 | 17.769 | 124.3 | 76863.8 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 123.5 | 62.79 | 99.96 | 16.886 | 124.3 | 72431.9 / 4.26 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.3 | 20.82 | 26.35 | 16.956 | 179.4 | 85307.7 / 3.25 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 25.2 | 22.5 | 59.96 | 12.448 | 194.1 | 78791.6 / 3.28 | - | - | - | - | - |
| `honk_vless_vision` | 99.7 | 45.28 | 60.91 | 27.291 | 135.9 | 86150.0 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 150.4 | 66.37 | 114.06 | 16.84 | 134.6 | 75992.4 / 4.13 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 122.1 | 62.1 | 101.22 | 16.286 | 138.1 | 71775.7 / 4.34 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 24.2 | 20.98 | 26.41 | 17.352 | 179.1 | 82923.4 / 3.26 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 25.2 | 21.95 | 62.48 | 12.63 | 194.5 | 76984.9 / 3.4 | - | - | - | - | - |
| `honk_ss_aead` | 94.0 | 46.57 | 58.72 | 28.131 | 137.0 | 83085.9 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 149.8 | 65.54 | 89.13 | 16.846 | 123.9 | 76428.8 / 3.88 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 134.7 | 63.05 | 81.28 | 16.599 | 121.6 | 72330.9 / 4.17 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.0 | 19.2 | 22.32 | 27.301 | 149.8 | 84931.5 / 3.39 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.4 | 20.93 | 58.52 | 17.369 | 183.2 | 77536.3 / 3.34 | - | - | - | - | - |
| `honk_ss_2022` | 84.0 | 46.2 | 70.2 | 28.237 | 134.1 | 83985.8 / 3.45 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 136.7 | 65.94 | 89.13 | 19.103 | 124.8 | 75701.2 / 3.95 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 132.5 | 62.73 | 81.82 | 19.215 | 125.6 | 73134.4 / 4.13 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.1 | 19.27 | 23.31 | 30.408 | 138.9 | 84517.6 / 3.35 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.8 | 20.8 | 58.34 | 17.221 | 183.2 | 76681.4 / 3.42 | - | - | - | - | - |
| `honk_snell_v6` | 87.4 | 45.54 | 58.34 | 21.088 | 146.5 | 62291.4 / 4.28 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 150.6 | 66.67 | 87.32 | 14.496 | 176.0 | 57546.1 / 5.25 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 139.6 | 63.23 | 77.59 | 14.331 | 175.0 | 55697.3 / 5.54 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.6 | 19.18 | 23.9 | 19.45 | 153.9 | 58515.0 / 4.72 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 24.6 | 20.63 | 58.07 | 13.67 | 181.2 | 56242.0 / 4.84 | - | - | - | - | - |
| `honk_hy2` | 80.7 | 48.29 | 83.99 | 5.833 | 118.0 | 74814.9 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 152.2 | 68.77 | 114.28 | 3.515 | 127.0 | 66995.1 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 137.4 | 65.15 | 102.03 | 3.408 | 128.3 | 63727.8 / 4.05 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.9 | 22.07 | 43.62 | 3.26 | 118.6 | 70177.8 / 3.54 | - | - | - | - | - |
| `concord_tun_system_hy2` | 26.6 | 23.32 | 79.7 | 2.966 | 129.5 | 65833.0 / 3.62 | - | - | - | - | - |
| `honk_trojan` | 86.1 | 47.93 | 59.74 | 26.906 | 136.2 | 85420.9 / 3.4 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 149.1 | 66.25 | 112.09 | 17.849 | 123.4 | 77683.4 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 136.4 | 62.44 | 99.02 | 17.337 | 124.9 | 72212.5 / 4.23 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.2 | 20.98 | 27.34 | 17.631 | 179.3 | 84095.8 / 3.4 | - | - | - | - | - |
| `concord_tun_system_trojan` | 25.4 | 22.44 | 59.68 | 13.173 | 194.6 | 79376.1 / 3.31 | - | - | - | - | - |
| `honk_vmess` | 82.8 | 46.48 | 61.95 | 19.524 | 140.8 | 81008.1 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 163.7 | 64.54 | 105.23 | 16.468 | 117.2 | 75059.4 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 132.7 | 62.09 | 94.58 | 16.448 | 121.3 | 72151.9 / 4.16 | - | - | - | - | - |
| `honk_anytls` | 86.4 | 46.54 | 67.8 | 21.155 | 139.8 | 86876.6 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 147.3 | 66.62 | 96.22 | 18.86 | 141.8 | 72012.1 / 4.3 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 147.7 | 63.25 | 85.21 | 18.073 | 147.4 | 68749.9 / 4.51 | - | - | - | - | - |
| `honk_tuic` | 82.3 | 44.59 | 82.02 | 5.176 | 106.4 | 78767.8 / 3.19 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 148.1 | 68.0 | 113.95 | 3.631 | 127.4 | 68426.7 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 135.3 | 65.25 | 101.21 | 3.57 | 128.3 | 65992.5 / 3.9 | - | - | - | - | - |
| `honk_naive` | 93.2 | 48.92 | 62.68 | 13.446 | 133.5 | 88315.5 / 2.7 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 85.7 | 48.32 | 57.0 | 14.641 | 157.7 | 85046.9 / 3.12 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 92.5 | 49.55 | 131.05 | 4.496 | 70.5 | 74174.6 / 3.6 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 128.98G / 187.8k / 50.3M | 66.91G / 120.8k / 114.1M | 63.98G / 112.3k / 87.1M | 62.78G / 122.7k / 26.8M | 51.68G / 119.7k / 47.9M |
| **VLESS+TLS** | 27.43G / 87.3k / 62.3M | 17.77G / 76.9k / 110.5M | 16.89G / 72.4k / 100.0M | 16.96G / 85.3k / 26.4M | 12.45G / 78.8k / 60.0M |
| **VLESS+Vision** | 27.29G / 86.2k / 60.9M | 16.84G / 76.0k / 114.1M | 16.29G / 71.8k / 101.2M | 17.35G / 82.9k / 26.4M | 12.63G / 77.0k / 62.5M |
| **SS AEAD** | 28.13G / 83.1k / 58.7M | 16.85G / 76.4k / 89.1M | 16.60G / 72.3k / 81.3M | 27.30G / 84.9k / 22.3M | 17.37G / 77.5k / 58.5M |
| **SS-2022** | 28.24G / 84.0k / 70.2M | 19.10G / 75.7k / 89.1M | 19.21G / 73.1k / 81.8M | 30.41G / 84.5k / 23.3M | 17.22G / 76.7k / 58.3M |
| **Snell v6** | 21.09G / 62.3k / 58.3M | 14.50G / 57.5k / 87.3M | 14.33G / 55.7k / 77.6M | 19.45G / 58.5k / 23.9M | 13.67G / 56.2k / 58.1M |
| **Hysteria2** | 5.83G / 74.8k / 84.0M | 3.52G / 67.0k / 114.3M | 3.41G / 63.7k / 102.0M | 3.26G / 70.2k / 43.6M | 2.97G / 65.8k / 79.7M |
| **Trojan+TLS** | 26.91G / 85.4k / 59.7M | 17.85G / 77.7k / 112.1M | 17.34G / 72.2k / 99.0M | 17.63G / 84.1k / 27.3M | 13.17G / 79.4k / 59.7M |
| **VMess** | 19.52G / 81.0k / 62.0M | 16.47G / 75.1k / 105.2M | 16.45G / 72.2k / 94.6M | - | - |
| **AnyTLS** | 21.16G / 86.9k / 67.8M | 18.86G / 72.0k / 96.2M | 18.07G / 68.7k / 85.2M | - | - |
| **TUIC** | 5.18G / 78.8k / 82.0M | 3.63G / 68.4k / 114.0M | 3.57G / 66.0k / 101.2M | - | - |
| **Naive** | 13.45G / 88.3k / 62.7M | - | - | - | - |
| **TrustTunnel H2** | 14.64G / 85.0k / 57.0M | - | - | - | - |
| **TrustTunnel H3** | 4.50G / 74.2k / 131.1M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +92.8% (honk better) | +55.5% (honk better) | -55.9% (honk better) |
| Direct (honk eBPF vs honk TUN) | +145.7% (honk better) | +51.5% (honk better) | -49.1% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +0.8% (honk better) | +6.1% (honk better) | +90.6% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -18.0% (sing-box better) | +10.4% (honk better) | +13.4% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +1.4% (honk better) | +10.9% (honk better) | -43.4% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +170.9% (honk better) | +64.6% (honk better) | -58.3% (honk better) |
| Direct (honk TUN vs concord TUN system) | +1.6% (honk better) | +3.6% (honk better) | +106.4% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +101.6% (honk better) | +67.3% (honk better) | -42.3% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +54.4% (honk better) | +13.5% (honk better) | -43.6% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +62.5% (honk better) | +20.5% (honk better) | -37.6% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +62.1% (honk better) | +13.4% (honk better) | -46.6% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +67.6% (honk better) | +20.0% (honk better) | -39.8% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +67.0% (honk better) | +8.7% (honk better) | -34.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +69.5% (honk better) | +14.9% (honk better) | -27.8% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +47.8% (honk better) | +10.9% (honk better) | -21.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +47.0% (honk better) | +14.8% (honk better) | -14.2% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +45.5% (honk better) | +8.2% (honk better) | -33.2% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +47.1% (honk better) | +11.8% (honk better) | -24.8% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +65.9% (honk better) | +11.7% (honk better) | -26.5% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +71.2% (honk better) | +17.4% (honk better) | -17.7% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +105.5% (honk better) | +53.0% (honk better) | +87.9% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +149.6% (honk better) | +56.9% (honk better) | +5.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +61.8% (honk better) | +2.3% (honk better) | +136.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +120.4% (honk better) | +10.7% (honk better) | +4.0% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +57.3% (honk better) | +3.9% (honk better) | +130.6% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +116.1% (honk better) | +11.9% (honk better) | -2.5% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +3.0% (honk better) | -2.2% (concord better) | +163.1% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +62.0% (honk better) | +7.2% (honk better) | +0.3% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -7.1% (concord better) | -0.6% (concord better) | +201.2% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +64.0% (honk better) | +9.5% (honk better) | +20.3% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +8.4% (honk better) | +6.5% (honk better) | +144.1% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +54.3% (honk better) | +10.8% (honk better) | +0.5% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +78.9% (honk better) | +6.6% (honk better) | +92.5% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +96.7% (honk better) | +13.6% (honk better) | +5.4% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 162
  bar [128.98, 52.489, 64.885, 63.308, 66.905, 63.984, 19.378, 62.777, 51.68, 27.433, 17.769, 16.886, 16.956, 12.448, 27.291, 16.84, 16.286, 17.352, 12.63, 28.131, 16.846, 16.599, 27.301, 17.369, 28.237, 19.103, 19.215, 30.408, 17.221, 21.088, 14.496, 14.331, 19.45, 13.67, 5.833, 3.515, 3.408, 3.26, 2.966, 26.906, 17.849, 17.337, 17.631, 13.173, 19.524, 16.468, 16.448, 21.155, 18.86, 18.073, 5.176, 3.631, 3.57, 13.446, 14.641, 4.496]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 296
  bar [50.29, 98.82, 49.28, 51.01, 114.14, 87.11, 236.93, 26.76, 47.87, 62.34, 110.5, 99.96, 26.35, 59.96, 60.91, 114.06, 101.22, 26.41, 62.48, 58.72, 89.13, 81.28, 22.32, 58.52, 70.2, 89.13, 81.82, 23.31, 58.34, 58.34, 87.32, 77.59, 23.9, 58.07, 83.99, 114.28, 102.03, 43.62, 79.7, 59.74, 112.09, 99.02, 27.34, 59.68, 61.95, 105.23, 94.58, 67.8, 96.22, 85.21, 82.02, 113.95, 101.21, 62.68, 57.0, 131.05]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 225356
  bar [187797.3, 123937.1, 124475.1, 130249.3, 120777.7, 112252.9, 75312.7, 122703.4, 119660.9, 87251.3, 76863.8, 72431.9, 85307.7, 78791.6, 86150.0, 75992.4, 71775.7, 82923.4, 76984.9, 83085.9, 76428.8, 72330.9, 84931.5, 77536.3, 83985.8, 75701.2, 73134.4, 84517.6, 76681.4, 62291.4, 57546.1, 55697.3, 58515.0, 56242.0, 74814.9, 66995.1, 63727.8, 70177.8, 65833.0, 85420.9, 77683.4, 72212.5, 84095.8, 79376.1, 81008.1, 75059.4, 72151.9, 86876.6, 72012.1, 68749.9, 78767.8, 68426.7, 65992.5, 88315.5, 85046.9, 74174.6]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8975 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 31 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 58 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1197, `ns_proxy.Tcp.RetransSegs` 20238 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1209 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15255, `ns_proxy.Tcp.RetransSegs` 32031 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 754, `ns_proxy.Tcp.RetransSegs` 344 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 57391, `ns_proxy.Tcp.RetransSegs` 6733 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 31148, `ns_proxy.Tcp.RetransSegs` 35073, `ns_upstream.TcpExt.PruneCalled` 11 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 405 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 996 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 463 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 983, `ns_proxy.Tcp.RetransSegs` 27006, `ns_upstream.TcpExt.PruneCalled` 2, `ns_upstream.TcpExt.RcvPruned` 1, `ns_upstream.TcpExt.TCPRcvQDrop` 1 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4, `ns_proxy.Tcp.RetransSegs` 5 |
| `honk_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5585, `ns_proxy.Tcp.RetransSegs` 958, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 361 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7470, `ns_proxy.Tcp.RetransSegs` 1245, `ns_upstream.Tcp.RetransSegs` 5961, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 461 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3197, `ns_proxy.Tcp.RetransSegs` 1053, `ns_upstream.Tcp.RetransSegs` 5262, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4189, `ns_proxy.Tcp.RetransSegs` 181, `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 385, `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2894, `ns_proxy.Tcp.RetransSegs` 59, `ns_upstream.Tcp.RetransSegs` 35 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5821, `ns_proxy.Tcp.RetransSegs` 1160, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 215 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7399, `ns_proxy.Tcp.RetransSegs` 1527, `ns_upstream.Tcp.RetransSegs` 2918, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 248 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2331, `ns_proxy.Tcp.RetransSegs` 1720, `ns_upstream.Tcp.RetransSegs` 3856, `ns_upstream.TcpExt.PruneCalled` 6 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3780, `ns_proxy.Tcp.RetransSegs` 194, `ns_upstream.Tcp.RetransSegs` 30 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2301, `ns_proxy.Tcp.RetransSegs` 80, `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5778, `ns_proxy.Tcp.RetransSegs` 1277, `ns_upstream.Tcp.RetransSegs` 15 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 260 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3355, `ns_proxy.Tcp.RetransSegs` 1517, `ns_upstream.Tcp.RetransSegs` 5148, `ns_upstream.TcpExt.PruneCalled` 21 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 286 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1939, `ns_proxy.Tcp.RetransSegs` 924, `ns_upstream.Tcp.RetransSegs` 6003, `ns_upstream.TcpExt.PruneCalled` 5 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5039, `ns_proxy.Tcp.RetransSegs` 774, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 38 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5683, `ns_proxy.Tcp.RetransSegs` 62, `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 32 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5453, `ns_proxy.Tcp.RetransSegs` 375, `ns_upstream.Tcp.RetransSegs` 23 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 165 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6235, `ns_proxy.Tcp.RetransSegs` 2305, `ns_upstream.Tcp.RetransSegs` 3608 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 235 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3546, `ns_proxy.Tcp.RetransSegs` 877, `ns_upstream.Tcp.RetransSegs` 3073 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7219, `ns_proxy.Tcp.RetransSegs` 1065, `ns_upstream.Tcp.RetransSegs` 37 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1670, `ns_proxy.Tcp.RetransSegs` 112, `ns_upstream.Tcp.RetransSegs` 76 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4879, `ns_proxy.Tcp.RetransSegs` 1143, `ns_upstream.Tcp.RetransSegs` 12 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 11 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6313, `ns_proxy.Tcp.RetransSegs` 360, `ns_upstream.Tcp.RetransSegs` 50 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3672, `ns_proxy.Tcp.RetransSegs` 362, `ns_upstream.Tcp.RetransSegs` 47 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5225, `ns_proxy.Tcp.RetransSegs` 830, `ns_upstream.Tcp.RetransSegs` 11 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1821, `ns_proxy.Tcp.RetransSegs` 161, `ns_upstream.Tcp.RetransSegs` 37 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 252 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3852 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 29 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 420, `ns_upstream.Tcp.RetransSegs` 23 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1591 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 131, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 7 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5615, `ns_proxy.Tcp.RetransSegs` 1490, `ns_upstream.Tcp.RetransSegs` 16 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 482 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7073, `ns_proxy.Tcp.RetransSegs` 2164, `ns_upstream.Tcp.RetransSegs` 6286 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 506 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3222, `ns_proxy.Tcp.RetransSegs` 1185, `ns_upstream.Tcp.RetransSegs` 6624 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3784, `ns_proxy.Tcp.RetransSegs` 204, `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4061, `ns_proxy.Tcp.RetransSegs` 70, `ns_upstream.Tcp.RetransSegs` 51 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1241 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3359, `ns_proxy.Tcp.RetransSegs` 487, `ns_upstream.Tcp.RetransSegs` 610, `ns_upstream.TcpExt.PruneCalled` 17 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 288 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7431, `ns_proxy.Tcp.RetransSegs` 1583, `ns_upstream.Tcp.RetransSegs` 7039, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 413 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3810, `ns_proxy.Tcp.RetransSegs` 1301, `ns_upstream.Tcp.RetransSegs` 6740 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5001, `ns_proxy.Tcp.RetransSegs` 642, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 94 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7686, `ns_proxy.Tcp.RetransSegs` 1979, `ns_upstream.Tcp.RetransSegs` 152 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3845, `ns_proxy.Tcp.RetransSegs` 1422, `ns_upstream.Tcp.RetransSegs` 259 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 105, `ns_upstream.Tcp.RetransSegs` 411 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3742 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 300, `ns_upstream.Tcp.RetransSegs` 29 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 665 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4638, `ns_upstream.Tcp.RetransSegs` 46 |
