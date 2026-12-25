# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.13 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 90.0 | 40.82 | 49.64 | 133.274 | 0.1 | 189888.9 / 2.78 | 27818.6 | 400216.7 / 0.111 | 0.2 | 87058.8 (0.766) | 41.72 |
| `honk_tun_direct` | 37.4 | 43.93 | 96.71 | 54.892 | 157.4 | 124404.5 / 3.56 | 28830.8 | 144985.8 / 0.34 | 103.9 | 68548.2 (0.972) | 72.82 |
| `honk_tun_redirect_direct` | 65.6 | 44.35 | 49.52 | 69.178 | 82.6 | 125313.2 / 2.48 | 19702.8 | 136106.2 / 0.37 | 100.6 | 79491.7 (0.507) | 49.51 |
| `honk_tproxy_direct` | 24.6 | 41.01 | 52.8 | 66.848 | 74.5 | 131589.4 / 2.28 | 20682.2 | 140736.2 / 0.317 | 88.1 | 73149.8 (0.616) | 52.74 |
| `singbox_ebpf_socket_assign_direct` | 149.4 | 64.9 | 115.88 | 66.06 | 80.0 | 120529.1 / 2.9 | 7999.6 | 78796.2 / 0.842 | 157.4 | 36551.4 (1.03) | 107.26 |
| `singbox_tun_go_direct` | 174.7 | 61.44 | 84.57 | 68.14 | 91.2 | 113187.9 / 3.06 | 6473.0 | 95650.7 / 0.321 | 56.4 | 36263.6 (0.75) | 84.57 |
| `singbox_tun_go_pure_direct` | 50.4 | 61.88 | 235.69 | 21.093 | 101.4 | 77484.8 / 2.43 | 8432.8 | 108791.9 / 0.283 | 55.7 | 68947.9 (0.785) | 89.07 |
| `concord_tproxy_direct` | 22.6 | 17.63 | 27.59 | 69.285 | 75.2 | 125026.1 / 2.42 | 11988.1 | 136946.1 / 0.331 | 103.6 | 71297.2 (0.585) | 19.73 |
| `concord_tun_system_direct` | 22.7 | 18.83 | 47.95 | 54.878 | 158.6 | 122055.5 / 3.55 | 20690.9 | 138608.2 / 0.355 | 106.2 | 68271.2 (0.689) | 24.61 |
| `honk_vless_tls` | 102.3 | 48.18 | 63.67 | 30.776 | 136.2 | 89370.4 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 135.5 | 65.96 | 106.56 | 19.006 | 124.0 | 79173.3 / 3.92 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 119.3 | 62.59 | 101.89 | 18.262 | 126.5 | 74013.7 / 4.16 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.9 | 21.01 | 27.2 | 18.333 | 179.7 | 87576.2 / 3.14 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 23.9 | 22.14 | 61.12 | 12.839 | 191.6 | 79667.3 / 3.28 | - | - | - | - | - |
| `honk_vless_vision` | 87.0 | 47.81 | 65.77 | 28.915 | 135.6 | 88272.4 / 3.3 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 134.9 | 66.94 | 116.09 | 17.69 | 135.5 | 77461.9 / 4.05 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 132.2 | 62.61 | 100.91 | 17.051 | 137.2 | 73903.7 / 4.21 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.7 | 20.95 | 26.96 | 17.298 | 177.7 | 85181.8 / 3.26 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.6 | 22.43 | 60.54 | 13.204 | 192.1 | 79043.2 / 3.3 | - | - | - | - | - |
| `honk_ss_aead` | 76.3 | 46.32 | 58.77 | 29.486 | 136.2 | 85284.8 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 146.9 | 65.42 | 87.79 | 17.298 | 122.8 | 77540.3 / 3.87 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 133.8 | 61.88 | 79.37 | 16.883 | 120.8 | 73871.4 / 4.04 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.0 | 19.23 | 22.24 | 27.905 | 149.1 | 85185.6 / 3.41 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.5 | 20.42 | 58.08 | 17.639 | 185.3 | 79220.7 / 3.3 | - | - | - | - | - |
| `honk_ss_2022` | 83.6 | 47.05 | 69.59 | 30.819 | 134.5 | 85554.6 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 146.9 | 65.12 | 90.36 | 19.453 | 123.6 | 76897.8 / 3.89 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 133.6 | 62.99 | 82.33 | 19.002 | 125.1 | 73514.1 / 4.04 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.4 | 19.21 | 23.68 | 30.704 | 139.1 | 85484.4 / 3.38 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.8 | 20.62 | 58.18 | 17.729 | 185.1 | 78966.9 / 3.3 | - | - | - | - | - |
| `honk_snell_v6` | 87.5 | 46.15 | 60.79 | 21.684 | 148.0 | 63859.1 / 4.2 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 147.9 | 66.37 | 86.73 | 15.399 | 177.5 | 59257.1 / 5.23 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 119.4 | 62.89 | 76.77 | 15.158 | 177.9 | 56868.5 / 5.41 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.6 | 19.2 | 23.61 | 20.02 | 154.6 | 59845.6 / 4.65 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 24.8 | 20.59 | 58.0 | 14.063 | 181.0 | 57089.7 / 4.82 | - | - | - | - | - |
| `honk_hy2` | 76.8 | 48.47 | 83.06 | 6.08 | 118.5 | 75873.3 / 3.25 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 152.6 | 68.66 | 110.59 | 3.423 | 125.9 | 65983.7 / 4.02 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 138.9 | 66.1 | 101.89 | 3.414 | 126.9 | 64028.3 / 4.07 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.6 | 22.06 | 43.8 | 3.379 | 118.9 | 73345.1 / 3.54 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.5 | 23.29 | 79.38 | 3.038 | 129.0 | 66463.5 / 3.68 | - | - | - | - | - |
| `honk_trojan` | 83.1 | 48.25 | 58.73 | 26.849 | 134.3 | 85614.1 / 3.47 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 154.7 | 65.96 | 108.36 | 17.29 | 123.8 | 76225.9 / 4.15 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 149.6 | 63.15 | 99.39 | 16.641 | 123.9 | 72746.6 / 4.23 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.3 | 20.69 | 26.34 | 16.191 | 176.6 | 85007.3 / 3.38 | - | - | - | - | - |
| `concord_tun_system_trojan` | 25.8 | 22.11 | 59.42 | 12.306 | 191.8 | 78955.6 / 3.3 | - | - | - | - | - |
| `honk_vmess` | 81.7 | 47.23 | 62.65 | 18.615 | 141.0 | 80456.8 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 150.5 | 66.14 | 104.63 | 16.046 | 117.9 | 74287.2 / 4.06 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 122.0 | 62.53 | 97.24 | 15.524 | 120.1 | 70132.5 / 4.47 | - | - | - | - | - |
| `honk_anytls` | 93.7 | 48.78 | 70.21 | 18.909 | 137.9 | 85333.4 / 3.04 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 137.2 | 66.62 | 95.38 | 18.158 | 141.5 | 71180.5 / 4.32 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 137.6 | 63.58 | 84.82 | 17.396 | 145.7 | 67687.3 / 4.57 | - | - | - | - | - |
| `honk_tuic` | 89.4 | 48.2 | 84.55 | 5.171 | 112.9 | 78453.7 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 136.6 | 67.87 | 111.66 | 3.631 | 128.1 | 67117.1 / 3.93 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 137.9 | 65.15 | 102.18 | 3.486 | 128.1 | 64983.9 / 3.98 | - | - | - | - | - |
| `honk_naive` | 91.4 | 48.92 | 63.24 | 13.053 | 131.7 | 88245.0 / 2.71 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 89.5 | 48.36 | 57.29 | 14.087 | 156.9 | 85033.2 / 3.13 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 80.2 | 49.52 | 138.42 | 4.328 | 69.9 | 74604.1 / 3.62 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 133.27G / 189.9k / 49.6M | 66.06G / 120.5k / 115.9M | 68.14G / 113.2k / 84.6M | 69.28G / 125.0k / 27.6M | 54.88G / 122.1k / 48.0M |
| **VLESS+TLS** | 30.78G / 89.4k / 63.7M | 19.01G / 79.2k / 106.6M | 18.26G / 74.0k / 101.9M | 18.33G / 87.6k / 27.2M | 12.84G / 79.7k / 61.1M |
| **VLESS+Vision** | 28.91G / 88.3k / 65.8M | 17.69G / 77.5k / 116.1M | 17.05G / 73.9k / 100.9M | 17.30G / 85.2k / 27.0M | 13.20G / 79.0k / 60.5M |
| **SS AEAD** | 29.49G / 85.3k / 58.8M | 17.30G / 77.5k / 87.8M | 16.88G / 73.9k / 79.4M | 27.91G / 85.2k / 22.2M | 17.64G / 79.2k / 58.1M |
| **SS-2022** | 30.82G / 85.6k / 69.6M | 19.45G / 76.9k / 90.4M | 19.00G / 73.5k / 82.3M | 30.70G / 85.5k / 23.7M | 17.73G / 79.0k / 58.2M |
| **Snell v6** | 21.68G / 63.9k / 60.8M | 15.40G / 59.3k / 86.7M | 15.16G / 56.9k / 76.8M | 20.02G / 59.8k / 23.6M | 14.06G / 57.1k / 58.0M |
| **Hysteria2** | 6.08G / 75.9k / 83.1M | 3.42G / 66.0k / 110.6M | 3.41G / 64.0k / 101.9M | 3.38G / 73.3k / 43.8M | 3.04G / 66.5k / 79.4M |
| **Trojan+TLS** | 26.85G / 85.6k / 58.7M | 17.29G / 76.2k / 108.4M | 16.64G / 72.7k / 99.4M | 16.19G / 85.0k / 26.3M | 12.31G / 79.0k / 59.4M |
| **VMess** | 18.61G / 80.5k / 62.6M | 16.05G / 74.3k / 104.6M | 15.52G / 70.1k / 97.2M | - | - |
| **AnyTLS** | 18.91G / 85.3k / 70.2M | 18.16G / 71.2k / 95.4M | 17.40G / 67.7k / 84.8M | - | - |
| **TUIC** | 5.17G / 78.5k / 84.5M | 3.63G / 67.1k / 111.7M | 3.49G / 65.0k / 102.2M | - | - |
| **Naive** | 13.05G / 88.2k / 63.2M | - | - | - | - |
| **TrustTunnel H2** | 14.09G / 85.0k / 57.3M | - | - | - | - |
| **TrustTunnel H3** | 4.33G / 74.6k / 138.4M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +101.7% (honk better) | +57.5% (honk better) | -57.2% (honk better) |
| Direct (honk eBPF vs honk TUN) | +142.8% (honk better) | +52.6% (honk better) | -48.7% (honk better) |
| Direct (honk TProxy vs concord TProxy) | -3.5% (concord better) | +5.2% (honk better) | +91.4% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -19.4% (sing-box better) | +9.9% (honk better) | +14.4% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +1.5% (honk better) | +10.7% (honk better) | -41.4% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +160.2% (honk better) | +60.6% (honk better) | -59.0% (honk better) |
| Direct (honk TUN vs concord TUN system) | +0.0% (honk better) | +1.9% (honk better) | +101.7% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +95.6% (honk better) | +67.8% (honk better) | -41.3% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +61.9% (honk better) | +12.9% (honk better) | -40.2% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +68.5% (honk better) | +20.7% (honk better) | -37.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +63.5% (honk better) | +14.0% (honk better) | -43.3% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +69.6% (honk better) | +19.4% (honk better) | -34.8% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +70.5% (honk better) | +10.0% (honk better) | -33.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +74.6% (honk better) | +15.5% (honk better) | -26.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +58.4% (honk better) | +11.3% (honk better) | -23.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +62.2% (honk better) | +16.4% (honk better) | -15.5% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +40.8% (honk better) | +7.8% (honk better) | -29.9% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +43.1% (honk better) | +12.3% (honk better) | -20.8% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +77.6% (honk better) | +15.0% (honk better) | -24.9% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +78.1% (honk better) | +18.5% (honk better) | -18.5% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +92.4% (honk better) | +51.9% (honk better) | +79.9% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +142.9% (honk better) | +55.6% (honk better) | +3.5% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +67.9% (honk better) | +2.0% (honk better) | +134.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +139.7% (honk better) | +12.2% (honk better) | +4.2% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +67.2% (honk better) | +3.6% (honk better) | +144.0% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +119.0% (honk better) | +11.7% (honk better) | +8.6% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +5.7% (honk better) | +0.1% (honk better) | +164.3% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +67.2% (honk better) | +7.7% (honk better) | +1.2% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | +0.4% (honk better) | +0.1% (honk better) | +193.9% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +73.8% (honk better) | +8.3% (honk better) | +19.6% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +8.3% (honk better) | +6.7% (honk better) | +157.5% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +54.2% (honk better) | +11.9% (honk better) | +4.8% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +79.9% (honk better) | +3.4% (honk better) | +89.6% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +100.1% (honk better) | +14.2% (honk better) | +4.6% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 167
  bar [133.274, 54.892, 69.178, 66.848, 66.06, 68.14, 21.093, 69.285, 54.878, 30.776, 19.006, 18.262, 18.333, 12.839, 28.915, 17.69, 17.051, 17.298, 13.204, 29.486, 17.298, 16.883, 27.905, 17.639, 30.819, 19.453, 19.002, 30.704, 17.729, 21.684, 15.399, 15.158, 20.02, 14.063, 6.08, 3.423, 3.414, 3.379, 3.038, 26.849, 17.29, 16.641, 16.191, 12.306, 18.615, 16.046, 15.524, 18.909, 18.158, 17.396, 5.171, 3.631, 3.486, 13.053, 14.087, 4.328]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 294
  bar [49.64, 96.71, 49.52, 52.8, 115.88, 84.57, 235.69, 27.59, 47.95, 63.67, 106.56, 101.89, 27.2, 61.12, 65.77, 116.09, 100.91, 26.96, 60.54, 58.77, 87.79, 79.37, 22.24, 58.08, 69.59, 90.36, 82.33, 23.68, 58.18, 60.79, 86.73, 76.77, 23.61, 58.0, 83.06, 110.59, 101.89, 43.8, 79.38, 58.73, 108.36, 99.39, 26.34, 59.42, 62.65, 104.63, 97.24, 70.21, 95.38, 84.82, 84.55, 111.66, 102.18, 63.24, 57.29, 138.42]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 227866
  bar [189888.9, 124404.5, 125313.2, 131589.4, 120529.1, 113187.9, 77484.8, 125026.1, 122055.5, 89370.4, 79173.3, 74013.7, 87576.2, 79667.3, 88272.4, 77461.9, 73903.7, 85181.8, 79043.2, 85284.8, 77540.3, 73871.4, 85185.6, 79220.7, 85554.6, 76897.8, 73514.1, 85484.4, 78966.9, 63859.1, 59257.1, 56868.5, 59845.6, 57089.7, 75873.3, 65983.7, 64028.3, 73345.1, 66463.5, 85614.1, 76225.9, 72746.6, 85007.3, 78955.6, 80456.8, 74287.2, 70132.5, 85333.4, 71180.5, 67687.3, 78453.7, 67117.1, 64983.9, 88245.0, 85033.2, 74604.1]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 27632 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1311 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 571, `ns_proxy.Tcp.RetransSegs` 283 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 4 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1147, `ns_proxy.Tcp.RetransSegs` 13668, `ns_upstream.TcpExt.PruneCalled` 3 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 226 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5582, `ns_proxy.Tcp.RetransSegs` 32796 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2379 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 945, `ns_proxy.Tcp.RetransSegs` 6787 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 39293, `ns_proxy.Tcp.RetransSegs` 6225 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4536 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 984 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1071, `ns_proxy.Tcp.RetransSegs` 42958, `ns_upstream.TcpExt.PruneCalled` 12 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1776 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 678, `ns_proxy.Tcp.RetransSegs` 7 |
| `honk_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 72 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5793, `ns_proxy.Tcp.RetransSegs` 1785, `ns_upstream.Tcp.RetransSegs` 14 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 576 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6881, `ns_proxy.Tcp.RetransSegs` 2758, `ns_upstream.Tcp.RetransSegs` 6743, `ns_upstream.TcpExt.PruneCalled` 15 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 615 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3306, `ns_proxy.Tcp.RetransSegs` 2234, `ns_upstream.Tcp.RetransSegs` 6574 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4323, `ns_proxy.Tcp.RetransSegs` 133, `ns_upstream.Tcp.RetransSegs` 4 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 522, `ns_upstream.Tcp.RetransSegs` 11 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3965, `ns_proxy.Tcp.RetransSegs` 63, `ns_upstream.Tcp.RetransSegs` 26 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6774, `ns_proxy.Tcp.RetransSegs` 722, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 362 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7044, `ns_proxy.Tcp.RetransSegs` 1483, `ns_upstream.Tcp.RetransSegs` 3993, `ns_upstream.TcpExt.PruneCalled` 10 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 339 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3222, `ns_proxy.Tcp.RetransSegs` 3821, `ns_upstream.Tcp.RetransSegs` 3818, `ns_upstream.TcpExt.PruneCalled` 21 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2424, `ns_proxy.Tcp.RetransSegs` 155, `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2963, `ns_proxy.Tcp.RetransSegs` 68, `ns_upstream.Tcp.RetransSegs` 43 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 26 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5712, `ns_proxy.Tcp.RetransSegs` 963, `ns_upstream.Tcp.RetransSegs` 19 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 290 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3377, `ns_proxy.Tcp.RetransSegs` 880, `ns_upstream.Tcp.RetransSegs` 4628 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3, `ns_upstream.Tcp.RetransSegs` 204 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1824, `ns_proxy.Tcp.RetransSegs` 934, `ns_upstream.Tcp.RetransSegs` 4140, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 60 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4731, `ns_proxy.Tcp.RetransSegs` 759, `ns_upstream.Tcp.RetransSegs` 53 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 724, `ns_upstream.Tcp.RetransSegs` 119 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7572, `ns_proxy.Tcp.RetransSegs` 64, `ns_upstream.Tcp.RetransSegs` 11 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5783, `ns_proxy.Tcp.RetransSegs` 591, `ns_upstream.Tcp.RetransSegs` 22 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 138 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6479, `ns_proxy.Tcp.RetransSegs` 1877, `ns_upstream.Tcp.RetransSegs` 3759, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 277 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2983, `ns_proxy.Tcp.RetransSegs` 1995, `ns_upstream.Tcp.RetransSegs` 3384 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7063, `ns_proxy.Tcp.RetransSegs` 1202, `ns_upstream.Tcp.RetransSegs` 36 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5156, `ns_proxy.Tcp.RetransSegs` 107, `ns_upstream.Tcp.RetransSegs` 37 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4737, `ns_proxy.Tcp.RetransSegs` 783, `ns_upstream.Tcp.RetransSegs` 13 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5905, `ns_proxy.Tcp.RetransSegs` 329, `ns_upstream.Tcp.RetransSegs` 42 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 48 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3246, `ns_proxy.Tcp.RetransSegs` 334, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 16 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4511, `ns_proxy.Tcp.RetransSegs` 681, `ns_upstream.Tcp.RetransSegs` 18 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3790, `ns_proxy.Tcp.RetransSegs` 139, `ns_upstream.Tcp.RetransSegs` 68 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 269, `ns_upstream.Tcp.RetransSegs` 7 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3651 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 26 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 369, `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1501 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 359, `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 737 |
| `honk_trojan` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5538, `ns_proxy.Tcp.RetransSegs` 912, `ns_upstream.Tcp.RetransSegs` 22 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 444 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7181, `ns_proxy.Tcp.RetransSegs` 2863, `ns_upstream.Tcp.RetransSegs` 5124 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 478 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2918, `ns_proxy.Tcp.RetransSegs` 1096, `ns_upstream.Tcp.RetransSegs` 3111, `ns_upstream.TcpExt.PruneCalled` 6 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2851, `ns_proxy.Tcp.RetransSegs` 178, `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4639, `ns_proxy.Tcp.RetransSegs` 68, `ns_upstream.Tcp.RetransSegs` 30 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1309 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2665, `ns_proxy.Tcp.RetransSegs` 623, `ns_upstream.Tcp.RetransSegs` 28, `ns_upstream.TcpExt.PruneCalled` 23 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 340 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6761, `ns_proxy.Tcp.RetransSegs` 1028, `ns_upstream.Tcp.RetransSegs` 6864 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 311 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3471, `ns_proxy.Tcp.RetransSegs` 1164, `ns_upstream.Tcp.RetransSegs` 5868 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4970, `ns_proxy.Tcp.RetransSegs` 909, `ns_upstream.Tcp.RetransSegs` 22 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6591, `ns_proxy.Tcp.RetransSegs` 1290, `ns_upstream.Tcp.RetransSegs` 469, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 43 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3074, `ns_proxy.Tcp.RetransSegs` 1683, `ns_upstream.Tcp.RetransSegs` 246 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 612, `ns_upstream.Tcp.RetransSegs` 413 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3653 |
| `singbox_ebpf_tuic` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 4 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 17 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 30 |
| `honk_naive` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3, `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 4 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 377, `ns_upstream.Tcp.RetransSegs` 13 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 801, `ns_upstream.Tcp.RetransSegs` 4 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4743, `ns_upstream.Tcp.RetransSegs` 53 |
