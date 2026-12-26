# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.15 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 102.8 | 44.18 | 54.92 | 128.244 | 0.2 | 182415.3 / 2.96 | 30112.3 | 415175.0 / 0.101 | 0.2 | 86229.8 (0.834) | 45.27 |
| `honk_tun_direct` | 37.4 | 43.74 | 95.38 | 53.061 | 158.2 | 120703.3 / 3.5 | 28600.9 | 139028.9 / 0.362 | 102.4 | 67014.4 (1.007) | 72.61 |
| `honk_tun_redirect_direct` | 64.9 | 43.39 | 48.92 | 68.377 | 79.5 | 123196.9 / 2.5 | 20798.2 | 138467.2 / 0.358 | 103.4 | 76974.4 (0.501) | 48.89 |
| `honk_tproxy_direct` | 39.0 | 39.96 | 53.07 | 67.031 | 75.1 | 130455.4 / 2.38 | 22079.6 | 140573.8 / 0.311 | 87.5 | 71052.7 (0.748) | 52.8 |
| `singbox_ebpf_socket_assign_direct` | 133.4 | 65.48 | 114.2 | 68.965 | 83.1 | 120272.4 / 2.91 | 9138.2 | 78275.7 / 0.897 | 157.4 | 36777.4 (1.077) | 107.68 |
| `singbox_tun_go_direct` | 173.6 | 61.99 | 86.14 | 69.452 | 85.7 | 112671.5 / 3.09 | 6394.0 | 93558.2 / 0.534 | 56.3 | 36031.2 (0.783) | 86.14 |
| `singbox_tun_go_pure_direct` | 51.4 | 62.27 | 235.67 | 20.273 | 101.4 | 75812.7 / 2.48 | 8707.6 | 106534.8 / 0.294 | 55.9 | 65357.3 (0.871) | 90.12 |
| `concord_tproxy_direct` | 22.8 | 17.76 | 19.79 | 66.716 | 80.2 | 121348.7 / 2.49 | 11284.6 | 134589.9 / 0.331 | 103.1 | 69228.6 (0.619) | 19.79 |
| `concord_tun_system_direct` | 23.9 | 18.87 | 47.76 | 53.001 | 158.4 | 119748.8 / 3.62 | 19847.8 | 133912.2 / 0.387 | 106.4 | 67573.8 (0.678) | 24.44 |
| `honk_vless_tls` | 90.7 | 49.15 | 66.22 | 26.963 | 136.4 | 85291.8 / 3.4 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 150.8 | 66.75 | 108.02 | 17.196 | 123.8 | 75136.9 / 4.14 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 121.9 | 63.28 | 105.47 | 16.515 | 125.8 | 71781.1 / 4.32 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.3 | 20.89 | 27.2 | 17.508 | 178.5 | 84453.0 / 3.33 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.8 | 22.21 | 59.43 | 12.565 | 193.9 | 78166.9 / 3.35 | - | - | - | - | - |
| `honk_vless_vision` | 94.2 | 48.79 | 64.17 | 28.362 | 135.8 | 85953.5 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 149.4 | 66.23 | 106.69 | 17.034 | 136.4 | 75017.1 / 4.14 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 134.0 | 62.73 | 100.53 | 17.179 | 137.1 | 72687.9 / 4.25 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.6 | 20.96 | 26.96 | 17.699 | 179.8 | 83668.9 / 3.26 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.3 | 22.06 | 60.18 | 13.769 | 193.8 | 78089.8 / 3.38 | - | - | - | - | - |
| `honk_ss_aead` | 84.5 | 46.39 | 58.18 | 29.62 | 137.0 | 83563.8 / 3.3 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 148.0 | 65.45 | 89.12 | 17.672 | 123.5 | 77453.6 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 146.4 | 61.96 | 79.48 | 17.89 | 119.3 | 72645.9 / 4.15 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.3 | 19.25 | 22.34 | 26.522 | 149.3 | 84182.6 / 3.39 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.9 | 20.58 | 58.3 | 18.026 | 179.1 | 77967.4 / 3.35 | - | - | - | - | - |
| `honk_ss_2022` | 98.5 | 46.71 | 71.19 | 30.342 | 136.1 | 84424.0 / 3.31 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 146.9 | 65.15 | 88.99 | 19.841 | 125.6 | 76715.6 / 3.87 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 119.4 | 62.22 | 80.12 | 19.299 | 127.7 | 72636.9 / 4.11 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.2 | 19.29 | 23.21 | 30.972 | 139.0 | 84594.2 / 3.32 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.5 | 20.83 | 58.41 | 17.934 | 184.6 | 78044.1 / 3.34 | - | - | - | - | - |
| `honk_snell_v6` | 100.4 | 46.6 | 60.61 | 21.839 | 148.0 | 63895.4 / 4.19 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 148.2 | 65.85 | 87.32 | 15.454 | 177.9 | 59035.9 / 5.16 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 133.5 | 63.24 | 78.27 | 15.259 | 177.9 | 56883.6 / 5.42 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.1 | 19.12 | 23.48 | 21.356 | 155.9 | 60350.8 / 4.55 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.6 | 20.55 | 57.88 | 14.492 | 182.2 | 57043.9 / 4.77 | - | - | - | - | - |
| `honk_hy2` | 86.1 | 48.15 | 83.46 | 6.497 | 118.6 | 76288.1 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 150.9 | 68.16 | 111.96 | 3.472 | 124.8 | 67855.1 / 3.81 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 134.0 | 65.41 | 99.02 | 3.494 | 127.6 | 65535.9 / 3.93 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.3 | 21.84 | 43.71 | 3.443 | 119.2 | 74457.1 / 3.29 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.6 | 23.14 | 79.28 | 2.997 | 130.0 | 67249.9 / 3.56 | - | - | - | - | - |
| `honk_trojan` | 105.4 | 48.72 | 60.48 | 28.924 | 136.4 | 86664.4 / 3.47 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 149.9 | 66.17 | 107.84 | 17.783 | 123.4 | 77086.3 / 4.06 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 136.8 | 62.88 | 99.98 | 17.171 | 125.0 | 73507.0 / 4.21 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.0 | 20.82 | 26.63 | 18.397 | 180.3 | 85875.8 / 3.29 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.8 | 22.24 | 60.68 | 13.38 | 194.5 | 79864.0 / 3.29 | - | - | - | - | - |
| `honk_vmess` | 89.1 | 47.31 | 64.54 | 19.825 | 143.3 | 80700.3 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 147.0 | 66.3 | 106.8 | 16.339 | 116.8 | 74045.4 / 4.08 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 133.8 | 62.57 | 95.67 | 15.952 | 120.4 | 70972.6 / 4.2 | - | - | - | - | - |
| `honk_anytls` | 91.3 | 48.95 | 68.82 | 20.47 | 140.5 | 84956.9 / 2.9 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 148.9 | 65.94 | 93.58 | 18.595 | 143.2 | 70718.3 / 4.39 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 121.2 | 63.57 | 86.39 | 17.614 | 145.3 | 67168.9 / 4.56 | - | - | - | - | - |
| `honk_tuic` | 86.5 | 48.16 | 85.89 | 5.004 | 109.8 | 76711.6 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 138.8 | 67.57 | 115.76 | 3.468 | 126.9 | 66466.2 / 3.9 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 135.0 | 65.75 | 101.2 | 3.479 | 127.6 | 64875.4 / 3.98 | - | - | - | - | - |
| `honk_naive` | 98.2 | 48.91 | 63.12 | 13.693 | 133.4 | 87092.8 / 2.75 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 89.7 | 48.43 | 65.05 | 14.55 | 158.2 | 84651.0 / 3.17 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 96.9 | 49.51 | 130.9 | 4.431 | 70.5 | 73831.6 / 3.58 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 128.24G / 182.4k / 54.9M | 68.97G / 120.3k / 114.2M | 69.45G / 112.7k / 86.1M | 66.72G / 121.3k / 19.8M | 53.00G / 119.7k / 47.8M |
| **VLESS+TLS** | 26.96G / 85.3k / 66.2M | 17.20G / 75.1k / 108.0M | 16.52G / 71.8k / 105.5M | 17.51G / 84.5k / 27.2M | 12.56G / 78.2k / 59.4M |
| **VLESS+Vision** | 28.36G / 86.0k / 64.2M | 17.03G / 75.0k / 106.7M | 17.18G / 72.7k / 100.5M | 17.70G / 83.7k / 27.0M | 13.77G / 78.1k / 60.2M |
| **SS AEAD** | 29.62G / 83.6k / 58.2M | 17.67G / 77.5k / 89.1M | 17.89G / 72.6k / 79.5M | 26.52G / 84.2k / 22.3M | 18.03G / 78.0k / 58.3M |
| **SS-2022** | 30.34G / 84.4k / 71.2M | 19.84G / 76.7k / 89.0M | 19.30G / 72.6k / 80.1M | 30.97G / 84.6k / 23.2M | 17.93G / 78.0k / 58.4M |
| **Snell v6** | 21.84G / 63.9k / 60.6M | 15.45G / 59.0k / 87.3M | 15.26G / 56.9k / 78.3M | 21.36G / 60.4k / 23.5M | 14.49G / 57.0k / 57.9M |
| **Hysteria2** | 6.50G / 76.3k / 83.5M | 3.47G / 67.9k / 112.0M | 3.49G / 65.5k / 99.0M | 3.44G / 74.5k / 43.7M | 3.00G / 67.2k / 79.3M |
| **Trojan+TLS** | 28.92G / 86.7k / 60.5M | 17.78G / 77.1k / 107.8M | 17.17G / 73.5k / 100.0M | 18.40G / 85.9k / 26.6M | 13.38G / 79.9k / 60.7M |
| **VMess** | 19.82G / 80.7k / 64.5M | 16.34G / 74.0k / 106.8M | 15.95G / 71.0k / 95.7M | - | - |
| **AnyTLS** | 20.47G / 85.0k / 68.8M | 18.59G / 70.7k / 93.6M | 17.61G / 67.2k / 86.4M | - | - |
| **TUIC** | 5.00G / 76.7k / 85.9M | 3.47G / 66.5k / 115.8M | 3.48G / 64.9k / 101.2M | - | - |
| **Naive** | 13.69G / 87.1k / 63.1M | - | - | - | - |
| **TrustTunnel H2** | 14.55G / 84.7k / 65.0M | - | - | - | - |
| **TrustTunnel H3** | 4.43G / 73.8k / 130.9M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +86.0% (honk better) | +51.7% (honk better) | -51.9% (honk better) |
| Direct (honk eBPF vs honk TUN) | +141.7% (honk better) | +51.1% (honk better) | -42.4% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +0.5% (honk better) | +7.5% (honk better) | +168.2% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -23.6% (sing-box better) | +7.1% (honk better) | +10.7% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | -1.5% (sing-box better) | +9.3% (honk better) | -43.2% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +161.7% (honk better) | +59.2% (honk better) | -59.5% (honk better) |
| Direct (honk TUN vs concord TUN system) | +0.1% (honk better) | +0.8% (honk better) | +99.7% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +84.7% (honk better) | +61.9% (honk better) | -36.2% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +56.8% (honk better) | +13.5% (honk better) | -38.7% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +63.3% (honk better) | +18.8% (honk better) | -37.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +66.5% (honk better) | +14.6% (honk better) | -39.9% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +65.1% (honk better) | +18.3% (honk better) | -36.2% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +67.6% (honk better) | +7.9% (honk better) | -34.7% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +65.6% (honk better) | +15.0% (honk better) | -26.8% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +52.9% (honk better) | +10.0% (honk better) | -20.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +57.2% (honk better) | +16.2% (honk better) | -11.1% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +41.3% (honk better) | +8.2% (honk better) | -30.6% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +43.1% (honk better) | +12.3% (honk better) | -22.6% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +87.1% (honk better) | +12.4% (honk better) | -25.5% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +85.9% (honk better) | +16.4% (honk better) | -15.7% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +92.2% (honk better) | +50.3% (honk better) | +177.5% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +142.0% (honk better) | +52.3% (honk better) | +15.0% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +54.0% (honk better) | +1.0% (honk better) | +143.5% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +114.6% (honk better) | +9.1% (honk better) | +11.4% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +60.2% (honk better) | +2.7% (honk better) | +138.0% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +106.0% (honk better) | +10.1% (honk better) | +6.6% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +11.7% (honk better) | -0.7% (concord better) | +160.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +64.3% (honk better) | +7.2% (honk better) | -0.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -2.0% (concord better) | -0.2% (concord better) | +206.7% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +69.2% (honk better) | +8.2% (honk better) | +21.9% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +2.3% (honk better) | +5.9% (honk better) | +158.1% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +50.7% (honk better) | +12.0% (honk better) | +4.7% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +88.7% (honk better) | +2.5% (honk better) | +90.9% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +116.8% (honk better) | +13.4% (honk better) | +5.3% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 161
  bar [128.244, 53.061, 68.377, 67.031, 68.965, 69.452, 20.273, 66.716, 53.001, 26.963, 17.196, 16.515, 17.508, 12.565, 28.362, 17.034, 17.179, 17.699, 13.769, 29.62, 17.672, 17.89, 26.522, 18.026, 30.342, 19.841, 19.299, 30.972, 17.934, 21.839, 15.454, 15.259, 21.356, 14.492, 6.497, 3.472, 3.494, 3.443, 2.997, 28.924, 17.783, 17.171, 18.397, 13.38, 19.825, 16.339, 15.952, 20.47, 18.595, 17.614, 5.004, 3.468, 3.479, 13.693, 14.55, 4.431]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 294
  bar [54.92, 95.38, 48.92, 53.07, 114.2, 86.14, 235.67, 19.79, 47.76, 66.22, 108.02, 105.47, 27.2, 59.43, 64.17, 106.69, 100.53, 26.96, 60.18, 58.18, 89.12, 79.48, 22.34, 58.3, 71.19, 88.99, 80.12, 23.21, 58.41, 60.61, 87.32, 78.27, 23.48, 57.88, 83.46, 111.96, 99.02, 43.71, 79.28, 60.48, 107.84, 99.98, 26.63, 60.68, 64.54, 106.8, 95.67, 68.82, 93.58, 86.39, 85.89, 115.76, 101.2, 63.12, 65.05, 130.9]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 218898
  bar [182415.3, 120703.3, 123196.9, 130455.4, 120272.4, 112671.5, 75812.7, 121348.7, 119748.8, 85291.8, 75136.9, 71781.1, 84453.0, 78166.9, 85953.5, 75017.1, 72687.9, 83668.9, 78089.8, 83563.8, 77453.6, 72645.9, 84182.6, 77967.4, 84424.0, 76715.6, 72636.9, 84594.2, 78044.1, 63895.4, 59035.9, 56883.6, 60350.8, 57043.9, 76288.1, 67855.1, 65535.9, 74457.1, 67249.9, 86664.4, 77086.3, 73507.0, 85875.8, 79864.0, 80700.3, 74045.4, 70972.6, 84956.9, 70718.3, 67168.9, 76711.6, 66466.2, 64875.4, 87092.8, 84651.0, 73831.6]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 17359 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 555 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 42, `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 42 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1104, `ns_proxy.Tcp.RetransSegs` 31991, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 48 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 990, `ns_proxy.Tcp.RetransSegs` 21103 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3280, `ns_proxy.Tcp.RetransSegs` 5278 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 437 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1126, `ns_proxy.Tcp.RetransSegs` 21627, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 193 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4303 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1611, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 26201, `ns_proxy.Tcp.RetransSegs` 16281, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 800 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4, `ns_proxy.Tcp.RetransSegs` 4 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5296, `ns_proxy.Tcp.RetransSegs` 915, `ns_upstream.Tcp.RetransSegs` 24 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 333 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6447, `ns_proxy.Tcp.RetransSegs` 1387, `ns_upstream.Tcp.RetransSegs` 5085, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 488 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3277, `ns_proxy.Tcp.RetransSegs` 2489, `ns_upstream.Tcp.RetransSegs` 2277, `ns_upstream.TcpExt.PruneCalled` 10 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4192, `ns_proxy.Tcp.RetransSegs` 196, `ns_upstream.Tcp.RetransSegs` 21 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2863, `ns_proxy.Tcp.RetransSegs` 70, `ns_upstream.Tcp.RetransSegs` 56 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5660, `ns_proxy.Tcp.RetransSegs` 1296, `ns_upstream.Tcp.RetransSegs` 23 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 7, `ns_upstream.Tcp.RetransSegs` 360 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7047, `ns_proxy.Tcp.RetransSegs` 2212, `ns_upstream.Tcp.RetransSegs` 4810 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 253 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2354, `ns_proxy.Tcp.RetransSegs` 1593, `ns_upstream.Tcp.RetransSegs` 5144 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3182, `ns_proxy.Tcp.RetransSegs` 200, `ns_upstream.Tcp.RetransSegs` 10 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 49, `ns_upstream.Tcp.RetransSegs` 5 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5745, `ns_proxy.Tcp.RetransSegs` 64, `ns_upstream.Tcp.RetransSegs` 32 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 21 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5810, `ns_proxy.Tcp.RetransSegs` 725, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 208 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3391, `ns_proxy.Tcp.RetransSegs` 1460, `ns_upstream.Tcp.RetransSegs` 5351, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 268 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1865, `ns_proxy.Tcp.RetransSegs` 879, `ns_upstream.Tcp.RetransSegs` 6678, `ns_upstream.TcpExt.PruneCalled` 8 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4629, `ns_proxy.Tcp.RetransSegs` 722, `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 49 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5578, `ns_proxy.Tcp.RetransSegs` 60, `ns_upstream.Tcp.RetransSegs` 42 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 8 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5931, `ns_proxy.Tcp.RetransSegs` 1061, `ns_upstream.Tcp.RetransSegs` 29 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 142 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6503, `ns_proxy.Tcp.RetransSegs` 2396, `ns_upstream.Tcp.RetransSegs` 4432 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3645, `ns_proxy.Tcp.RetransSegs` 2455, `ns_upstream.Tcp.RetransSegs` 2957 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 24 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6438, `ns_proxy.Tcp.RetransSegs` 1380, `ns_upstream.Tcp.RetransSegs` 45 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8513, `ns_proxy.Tcp.RetransSegs` 77, `ns_upstream.Tcp.RetransSegs` 68 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4881, `ns_proxy.Tcp.RetransSegs` 924, `ns_upstream.Tcp.RetransSegs` 4 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6292, `ns_proxy.Tcp.RetransSegs` 333, `ns_upstream.Tcp.RetransSegs` 44 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3232, `ns_proxy.Tcp.RetransSegs` 309, `ns_upstream.Tcp.RetransSegs` 27 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6201, `ns_proxy.Tcp.RetransSegs` 758, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 865, `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6588, `ns_proxy.Tcp.RetransSegs` 121, `ns_upstream.Tcp.RetransSegs` 44 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 283, `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3739 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 101 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 358, `ns_upstream.Tcp.RetransSegs` 65 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1665 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 114, `ns_upstream.Tcp.RetransSegs` 8 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5875, `ns_proxy.Tcp.RetransSegs` 750, `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 463 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6544, `ns_proxy.Tcp.RetransSegs` 2288, `ns_upstream.Tcp.RetransSegs` 4684, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 478 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2856, `ns_proxy.Tcp.RetransSegs` 1519, `ns_upstream.Tcp.RetransSegs` 3835, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3920, `ns_proxy.Tcp.RetransSegs` 195, `ns_upstream.Tcp.RetransSegs` 10 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3934, `ns_proxy.Tcp.RetransSegs` 79, `ns_upstream.Tcp.RetransSegs` 29 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 523 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3264, `ns_proxy.Tcp.RetransSegs` 628, `ns_upstream.Tcp.RetransSegs` 408, `ns_upstream.TcpExt.PruneCalled` 18 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 341 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6867, `ns_proxy.Tcp.RetransSegs` 841, `ns_upstream.Tcp.RetransSegs` 6756, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 269 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3162, `ns_proxy.Tcp.RetransSegs` 986, `ns_upstream.Tcp.RetransSegs` 6284, `ns_upstream.TcpExt.PruneCalled` 6 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5871, `ns_proxy.Tcp.RetransSegs` 728, `ns_upstream.Tcp.RetransSegs` 42 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 532, `ns_upstream.Tcp.RetransSegs` 13 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7314, `ns_proxy.Tcp.RetransSegs` 1321, `ns_upstream.Tcp.RetransSegs` 234 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 7 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3853, `ns_proxy.Tcp.RetransSegs` 2271, `ns_upstream.Tcp.RetransSegs` 252 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 199, `ns_upstream.Tcp.RetransSegs` 384 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3512 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 22 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 140 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 61 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 408, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 38 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 842, `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4609, `ns_upstream.Tcp.RetransSegs` 60 |
