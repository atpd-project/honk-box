# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `48.64 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 97.9 | 43.13 | 55.75 | 132.842 | 0.1 | 189166.4 / 2.81 | 30127.5 | 341787.1 / 0.135 | 0.1 | 91837.8 (0.775) | 43.88 |
| `honk_tun_direct` | 36.4 | 42.05 | 92.88 | 52.33 | 155.9 | 124101.6 / 3.52 | 28983.9 | 147104.2 / 0.351 | 107.9 | 68266.9 (1.008) | 67.64 |
| `honk_tun_redirect_direct` | 65.5 | 39.8 | 44.66 | 67.034 | 78.5 | 125373.5 / 2.43 | 20923.1 | 138302.2 / 0.385 | 103.4 | 79717.7 (0.494) | 44.61 |
| `honk_tproxy_direct` | 25.4 | 39.24 | 50.8 | 66.233 | 73.4 | 131409.2 / 2.29 | 19348.8 | 140828.0 / 0.325 | 87.2 | 73721.5 (0.592) | 50.34 |
| `singbox_ebpf_socket_assign_direct` | 148.1 | 65.01 | 115.01 | 67.918 | 82.8 | 120991.2 / 2.84 | 8308.7 | 78596.9 / 0.937 | 158.1 | 37302.2 (1.056) | 104.68 |
| `singbox_tun_go_direct` | 175.2 | 62.02 | 84.43 | 68.586 | 84.3 | 113612.5 / 3.05 | 6758.7 | 93766.2 / 0.603 | 56.6 | 36146.9 (0.81) | 84.43 |
| `singbox_tun_go_pure_direct` | 50.4 | 61.75 | 234.51 | 20.07 | 101.3 | 75480.5 / 2.49 | 8432.1 | 109355.5 / 0.279 | 56.2 | 67763.2 (0.813) | 89.27 |
| `concord_tproxy_direct` | 22.8 | 17.8 | 27.15 | 65.447 | 75.0 | 122918.7 / 2.5 | 11275.3 | 138728.1 / 0.317 | 105.6 | 70961.4 (0.581) | 19.25 |
| `concord_tun_system_direct` | 24.0 | 18.66 | 47.72 | 53.376 | 158.6 | 120669.9 / 3.43 | 20161.3 | 135517.3 / 0.389 | 105.6 | 68798.8 (0.648) | 24.74 |
| `honk_vless_tls` | 85.0 | 47.38 | 61.72 | 26.047 | 136.1 | 86478.6 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 152.4 | 65.77 | 109.95 | 17.35 | 123.3 | 76438.3 / 4.11 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 123.2 | 63.0 | 103.41 | 16.532 | 125.3 | 72485.7 / 4.31 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.2 | 20.97 | 27.39 | 17.89 | 177.5 | 86188.2 / 3.21 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 25.7 | 22.23 | 59.98 | 12.698 | 192.5 | 80152.7 / 3.31 | - | - | - | - | - |
| `honk_vless_vision` | 84.0 | 45.25 | 64.15 | 28.173 | 135.5 | 86527.3 / 3.41 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 149.1 | 65.94 | 109.67 | 16.94 | 135.7 | 76750.2 / 4.08 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 136.0 | 62.85 | 100.38 | 16.303 | 137.1 | 71891.6 / 4.26 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 24.2 | 20.48 | 26.61 | 16.834 | 177.5 | 82795.2 / 3.32 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.8 | 22.23 | 59.75 | 12.02 | 190.8 | 76641.7 / 3.37 | - | - | - | - | - |
| `honk_ss_aead` | 87.8 | 45.59 | 60.55 | 25.383 | 136.7 | 82831.2 / 3.31 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 140.7 | 64.8 | 88.1 | 16.542 | 123.6 | 76128.4 / 3.92 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 136.6 | 62.27 | 80.44 | 16.126 | 119.3 | 72937.9 / 4.13 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.5 | 19.24 | 22.25 | 26.474 | 149.5 | 84204.4 / 3.25 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.7 | 20.82 | 58.26 | 16.9 | 180.0 | 77152.7 / 3.37 | - | - | - | - | - |
| `honk_ss_2022` | 92.1 | 44.83 | 68.8 | 27.239 | 135.5 | 83814.0 / 3.31 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 150.7 | 65.11 | 89.31 | 18.595 | 124.6 | 76494.2 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 134.3 | 62.59 | 80.87 | 18.292 | 125.4 | 72185.6 / 4.11 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.6 | 19.66 | 23.72 | 27.995 | 137.3 | 83411.2 / 3.34 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.9 | 21.05 | 58.64 | 16.879 | 184.9 | 77697.6 / 3.34 | - | - | - | - | - |
| `honk_snell_v6` | 91.2 | 45.38 | 60.49 | 20.196 | 147.4 | 63344.4 / 4.22 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 148.7 | 66.72 | 87.48 | 14.962 | 177.3 | 58831.2 / 5.26 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 120.6 | 62.44 | 77.63 | 14.891 | 177.0 | 56759.8 / 5.44 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.3 | 18.88 | 23.17 | 20.049 | 154.6 | 59669.8 / 4.6 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 24.9 | 20.58 | 58.12 | 13.953 | 181.5 | 56864.9 / 4.85 | - | - | - | - | - |
| `honk_hy2` | 85.2 | 47.55 | 83.7 | 5.961 | 119.5 | 75790.9 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 150.7 | 68.88 | 115.26 | 3.556 | 128.1 | 67242.8 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 151.2 | 65.47 | 103.71 | 3.505 | 128.2 | 65461.1 / 3.97 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.5 | 22.09 | 43.92 | 3.36 | 118.9 | 75246.6 / 3.27 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.5 | 23.36 | 79.64 | 3.043 | 130.2 | 67757.0 / 3.52 | - | - | - | - | - |
| `honk_trojan` | 84.8 | 47.82 | 59.58 | 26.577 | 134.9 | 86047.9 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 138.8 | 66.94 | 101.78 | 17.526 | 122.9 | 77909.0 / 3.96 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 135.1 | 62.49 | 100.98 | 17.33 | 124.9 | 73482.2 / 4.18 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.0 | 20.79 | 26.79 | 17.001 | 176.8 | 85807.9 / 3.26 | - | - | - | - | - |
| `concord_tun_system_trojan` | 23.7 | 22.11 | 59.52 | 13.21 | 192.1 | 79853.8 / 3.27 | - | - | - | - | - |
| `honk_vmess` | 84.5 | 46.16 | 62.29 | 19.588 | 141.2 | 81067.3 / 3.25 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 147.4 | 66.54 | 108.68 | 16.273 | 118.0 | 74767.9 / 4.04 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 121.0 | 63.23 | 98.99 | 15.284 | 122.1 | 70660.3 / 4.24 | - | - | - | - | - |
| `honk_anytls` | 88.3 | 48.2 | 69.09 | 19.301 | 135.6 | 86068.0 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 149.3 | 66.89 | 94.79 | 18.087 | 141.6 | 70593.5 / 4.32 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 136.4 | 63.17 | 85.68 | 16.735 | 145.9 | 67151.3 / 4.63 | - | - | - | - | - |
| `honk_tuic` | 94.8 | 46.67 | 84.25 | 5.131 | 113.1 | 77949.1 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 153.1 | 68.19 | 112.48 | 3.509 | 126.1 | 67265.9 / 3.88 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 136.9 | 65.13 | 100.45 | 3.537 | 128.1 | 64710.1 / 3.97 | - | - | - | - | - |
| `honk_naive` | 92.2 | 48.73 | 65.29 | 13.125 | 132.3 | 86943.9 / 2.74 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 96.1 | 48.49 | 61.11 | 13.904 | 156.9 | 85092.4 / 3.11 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 84.7 | 47.69 | 133.15 | 4.487 | 71.6 | 74294.0 / 3.59 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 132.84G / 189.2k / 55.8M | 67.92G / 121.0k / 115.0M | 68.59G / 113.6k / 84.4M | 65.45G / 122.9k / 27.1M | 53.38G / 120.7k / 47.7M |
| **VLESS+TLS** | 26.05G / 86.5k / 61.7M | 17.35G / 76.4k / 110.0M | 16.53G / 72.5k / 103.4M | 17.89G / 86.2k / 27.4M | 12.70G / 80.2k / 60.0M |
| **VLESS+Vision** | 28.17G / 86.5k / 64.2M | 16.94G / 76.8k / 109.7M | 16.30G / 71.9k / 100.4M | 16.83G / 82.8k / 26.6M | 12.02G / 76.6k / 59.8M |
| **SS AEAD** | 25.38G / 82.8k / 60.5M | 16.54G / 76.1k / 88.1M | 16.13G / 72.9k / 80.4M | 26.47G / 84.2k / 22.2M | 16.90G / 77.2k / 58.3M |
| **SS-2022** | 27.24G / 83.8k / 68.8M | 18.59G / 76.5k / 89.3M | 18.29G / 72.2k / 80.9M | 28.00G / 83.4k / 23.7M | 16.88G / 77.7k / 58.6M |
| **Snell v6** | 20.20G / 63.3k / 60.5M | 14.96G / 58.8k / 87.5M | 14.89G / 56.8k / 77.6M | 20.05G / 59.7k / 23.2M | 13.95G / 56.9k / 58.1M |
| **Hysteria2** | 5.96G / 75.8k / 83.7M | 3.56G / 67.2k / 115.3M | 3.50G / 65.5k / 103.7M | 3.36G / 75.2k / 43.9M | 3.04G / 67.8k / 79.6M |
| **Trojan+TLS** | 26.58G / 86.0k / 59.6M | 17.53G / 77.9k / 101.8M | 17.33G / 73.5k / 101.0M | 17.00G / 85.8k / 26.8M | 13.21G / 79.9k / 59.5M |
| **VMess** | 19.59G / 81.1k / 62.3M | 16.27G / 74.8k / 108.7M | 15.28G / 70.7k / 99.0M | - | - |
| **AnyTLS** | 19.30G / 86.1k / 69.1M | 18.09G / 70.6k / 94.8M | 16.73G / 67.2k / 85.7M | - | - |
| **TUIC** | 5.13G / 77.9k / 84.2M | 3.51G / 67.3k / 112.5M | 3.54G / 64.7k / 100.5M | - | - |
| **Naive** | 13.12G / 86.9k / 65.3M | - | - | - | - |
| **TrustTunnel H2** | 13.90G / 85.1k / 61.1M | - | - | - | - |
| **TrustTunnel H3** | 4.49G / 74.3k / 133.2M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +95.6% (honk better) | +56.3% (honk better) | -51.5% (honk better) |
| Direct (honk eBPF vs honk TUN) | +153.9% (honk better) | +52.4% (honk better) | -40.0% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +1.2% (honk better) | +6.9% (honk better) | +87.1% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -23.7% (sing-box better) | +9.2% (honk better) | +10.0% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | -2.3% (sing-box better) | +10.4% (honk better) | -47.1% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +160.7% (honk better) | +64.4% (honk better) | -60.4% (honk better) |
| Direct (honk TUN vs concord TUN system) | -2.0% (concord better) | +2.8% (honk better) | +94.6% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +93.7% (honk better) | +66.5% (honk better) | -34.0% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +50.1% (honk better) | +13.1% (honk better) | -43.9% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +57.6% (honk better) | +19.3% (honk better) | -40.3% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +66.3% (honk better) | +12.7% (honk better) | -41.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +72.8% (honk better) | +20.4% (honk better) | -36.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +53.4% (honk better) | +8.8% (honk better) | -31.3% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +57.4% (honk better) | +13.6% (honk better) | -24.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +46.5% (honk better) | +9.6% (honk better) | -23.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +48.9% (honk better) | +16.1% (honk better) | -14.9% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +35.0% (honk better) | +7.7% (honk better) | -30.9% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +35.6% (honk better) | +11.6% (honk better) | -22.1% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +67.6% (honk better) | +12.7% (honk better) | -27.4% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +70.1% (honk better) | +15.8% (honk better) | -19.3% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +103.0% (honk better) | +53.9% (honk better) | +105.3% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +148.9% (honk better) | +56.8% (honk better) | +16.8% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +45.6% (honk better) | +0.3% (honk better) | +125.3% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +105.1% (honk better) | +7.9% (honk better) | +2.9% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +67.4% (honk better) | +4.5% (honk better) | +141.1% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +134.4% (honk better) | +12.9% (honk better) | +7.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | -4.1% (concord better) | -1.6% (concord better) | +172.1% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +50.2% (honk better) | +7.4% (honk better) | +3.9% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -2.7% (concord better) | +0.5% (honk better) | +190.1% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +61.4% (honk better) | +7.9% (honk better) | +17.3% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +0.7% (honk better) | +6.2% (honk better) | +161.1% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +44.7% (honk better) | +11.4% (honk better) | +4.1% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +77.4% (honk better) | +0.7% (honk better) | +90.6% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +95.9% (honk better) | +11.9% (honk better) | +5.1% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 167
  bar [132.842, 52.33, 67.034, 66.233, 67.918, 68.586, 20.07, 65.447, 53.376, 26.047, 17.35, 16.532, 17.89, 12.698, 28.173, 16.94, 16.303, 16.834, 12.02, 25.383, 16.542, 16.126, 26.474, 16.9, 27.239, 18.595, 18.292, 27.995, 16.879, 20.196, 14.962, 14.891, 20.049, 13.953, 5.961, 3.556, 3.505, 3.36, 3.043, 26.577, 17.526, 17.33, 17.001, 13.21, 19.588, 16.273, 15.284, 19.301, 18.087, 16.735, 5.131, 3.509, 3.537, 13.125, 13.904, 4.487]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 293
  bar [55.75, 92.88, 44.66, 50.8, 115.01, 84.43, 234.51, 27.15, 47.72, 61.72, 109.95, 103.41, 27.39, 59.98, 64.15, 109.67, 100.38, 26.61, 59.75, 60.55, 88.1, 80.44, 22.25, 58.26, 68.8, 89.31, 80.87, 23.72, 58.64, 60.49, 87.48, 77.63, 23.17, 58.12, 83.7, 115.26, 103.71, 43.92, 79.64, 59.58, 101.78, 100.98, 26.79, 59.52, 62.29, 108.68, 98.99, 69.09, 94.79, 85.68, 84.25, 112.48, 100.45, 65.29, 61.11, 133.15]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 226999
  bar [189166.4, 124101.6, 125373.5, 131409.2, 120991.2, 113612.5, 75480.5, 122918.7, 120669.9, 86478.6, 76438.3, 72485.7, 86188.2, 80152.7, 86527.3, 76750.2, 71891.6, 82795.2, 76641.7, 82831.2, 76128.4, 72937.9, 84204.4, 77152.7, 83814.0, 76494.2, 72185.6, 83411.2, 77697.6, 63344.4, 58831.2, 56759.8, 59669.8, 56864.9, 75790.9, 67242.8, 65461.1, 75246.6, 67757.0, 86047.9, 77909.0, 73482.2, 85807.9, 79853.8, 81067.3, 74767.9, 70660.3, 86068.0, 70593.5, 67151.3, 77949.1, 67265.9, 64710.1, 86943.9, 85092.4, 74294.0]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1048 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 230, `ns_proxy.Tcp.RetransSegs` 4 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 188 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1257, `ns_proxy.Tcp.RetransSegs` 32513 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1090, `ns_proxy.Tcp.RetransSegs` 46971 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2798, `ns_proxy.Tcp.RetransSegs` 184 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 749, `ns_proxy.Tcp.RetransSegs` 5621 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2619 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 898, `ns_proxy.Tcp.RetransSegs` 23034, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2219 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 510, `ns_proxy.Tcp.RetransSegs` 47 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1165, `ns_proxy.Tcp.RetransSegs` 32973, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 530 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 91, `ns_proxy.Tcp.RetransSegs` 3 |
| `honk_vless_tls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6382, `ns_proxy.Tcp.RetransSegs` 990, `ns_upstream.Tcp.RetransSegs` 37 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 317 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6930, `ns_proxy.Tcp.RetransSegs` 1090, `ns_upstream.Tcp.RetransSegs` 5443 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 341 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3718, `ns_proxy.Tcp.RetransSegs` 1136, `ns_upstream.Tcp.RetransSegs` 5686, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4573, `ns_proxy.Tcp.RetransSegs` 170, `ns_upstream.Tcp.RetransSegs` 50 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3842, `ns_proxy.Tcp.RetransSegs` 64, `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5761, `ns_proxy.Tcp.RetransSegs` 938, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 450 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7230, `ns_proxy.Tcp.RetransSegs` 1379, `ns_upstream.Tcp.RetransSegs` 4791, `ns_upstream.TcpExt.PruneCalled` 24 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 261 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2209, `ns_proxy.Tcp.RetransSegs` 1515, `ns_upstream.Tcp.RetransSegs` 4551, `ns_upstream.TcpExt.PruneCalled` 12 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3540, `ns_proxy.Tcp.RetransSegs` 160, `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3575, `ns_proxy.Tcp.RetransSegs` 74, `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5548, `ns_proxy.Tcp.RetransSegs` 1160, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 267 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3176, `ns_proxy.Tcp.RetransSegs` 1278, `ns_upstream.Tcp.RetransSegs` 3999, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 203 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1921, `ns_proxy.Tcp.RetransSegs` 836, `ns_upstream.Tcp.RetransSegs` 3580, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 15 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4735, `ns_proxy.Tcp.RetransSegs` 795, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 34 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3604, `ns_proxy.Tcp.RetransSegs` 49, `ns_upstream.Tcp.RetransSegs` 72 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5757, `ns_proxy.Tcp.RetransSegs` 793, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 180 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6314, `ns_proxy.Tcp.RetransSegs` 1415, `ns_upstream.Tcp.RetransSegs` 2904, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3621, `ns_proxy.Tcp.RetransSegs` 1405, `ns_upstream.Tcp.RetransSegs` 3480 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5894, `ns_proxy.Tcp.RetransSegs` 1352, `ns_upstream.Tcp.RetransSegs` 31 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6201, `ns_proxy.Tcp.RetransSegs` 89, `ns_upstream.Tcp.RetransSegs` 31 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4044, `ns_proxy.Tcp.RetransSegs` 773, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6299, `ns_proxy.Tcp.RetransSegs` 325, `ns_upstream.Tcp.RetransSegs` 87 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 8 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3379, `ns_proxy.Tcp.RetransSegs` 242, `ns_upstream.Tcp.RetransSegs` 112 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5009, `ns_proxy.Tcp.RetransSegs` 827, `ns_upstream.Tcp.RetransSegs` 10 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 224, `ns_upstream.Tcp.RetransSegs` 15 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4530, `ns_proxy.Tcp.RetransSegs` 129, `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 249 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3717 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 237 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 415, `ns_upstream.Tcp.RetransSegs` 49 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1482 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 637 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 36 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5508, `ns_proxy.Tcp.RetransSegs` 1084, `ns_upstream.Tcp.RetransSegs` 31 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 411 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6230, `ns_proxy.Tcp.RetransSegs` 1005, `ns_upstream.Tcp.RetransSegs` 4329, `ns_upstream.TcpExt.PruneCalled` 7 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 93 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3174, `ns_proxy.Tcp.RetransSegs` 3347, `ns_upstream.Tcp.RetransSegs` 6171 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2801, `ns_proxy.Tcp.RetransSegs` 163, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4319, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 30 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 849 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3415, `ns_proxy.Tcp.RetransSegs` 552, `ns_upstream.Tcp.RetransSegs` 581, `ns_upstream.TcpExt.PruneCalled` 10 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 276 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7401, `ns_proxy.Tcp.RetransSegs` 1286, `ns_upstream.Tcp.RetransSegs` 7648, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 400 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3451, `ns_proxy.Tcp.RetransSegs` 1180, `ns_upstream.Tcp.RetransSegs` 4212, `ns_upstream.TcpExt.PruneCalled` 3 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5263, `ns_proxy.Tcp.RetransSegs` 785, `ns_upstream.Tcp.RetransSegs` 36 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 10 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7293, `ns_proxy.Tcp.RetransSegs` 1885, `ns_upstream.Tcp.RetransSegs` 399, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3664, `ns_proxy.Tcp.RetransSegs` 1466, `ns_upstream.Tcp.RetransSegs` 290 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 582, `ns_upstream.Tcp.RetransSegs` 174 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3622 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 10, `ns_upstream.Tcp.RetransSegs` 16 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 352, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 21 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 748 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4206, `ns_upstream.Tcp.RetransSegs` 24 |
