# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.66 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 108.6 | 50.2 | 50.27 | 126.736 | 0.1 | 190500.3 / 2.86 | 31041.0 | 362486.6 / 0.125 | 0.2 | 85315.2 (0.866) | 38.32 |
| `honk_tun_direct` | 36.9 | 36.46 | 95.93 | 37.291 | 212.4 | 121218.6 / 2.74 | 30693.3 | 145264.4 / 0.348 | 106.0 | 66979.7 (1.018) | 55.41 |
| `honk_tun_redirect_direct` | 65.2 | 35.91 | 39.34 | 62.413 | 76.1 | 122270.9 / 2.52 | 19358.3 | 138893.7 / 0.365 | 105.2 | 76520.5 (0.528) | 39.34 |
| `honk_tproxy_direct` | 38.9 | 33.21 | 43.32 | 61.734 | 73.6 | 128767.1 / 2.36 | 20523.7 | 136892.8 / 0.322 | 87.4 | 72572.0 (0.654) | 43.23 |
| `singbox_ebpf_socket_assign_direct` | 149.9 | 65.18 | 115.74 | 63.242 | 81.2 | 119253.7 / 2.93 | 7850.0 | 78748.2 / 0.898 | 157.2 | 36409.5 (1.086) | 104.63 |
| `singbox_tun_go_direct` | 189.4 | 61.99 | 86.21 | 63.045 | 80.9 | 112087.7 / 3.06 | 5996.0 | 93644.4 / 0.63 | 56.6 | 35764.2 (0.819) | 86.21 |
| `singbox_tun_go_pure_direct` | 51.8 | 61.99 | 235.22 | 19.042 | 101.4 | 74975.3 / 2.5 | 8817.4 | 107758.2 / 0.279 | 56.0 | 68882.3 (0.807) | 88.87 |
| `concord_tproxy_direct` | 23.1 | 17.62 | 27.95 | 60.662 | 76.2 | 122926.9 / 2.52 | 11356.9 | 137849.1 / 0.301 | 104.7 | 71102.2 (0.593) | 20.05 |
| `concord_tun_system_direct` | 23.5 | 19.01 | 48.08 | 51.896 | 158.0 | 121843.9 / 3.51 | 20328.8 | 137336.9 / 0.382 | 105.0 | 67952.2 (0.696) | 25.31 |
| `honk_vless_tls` | 89.2 | 54.39 | 60.8 | 29.502 | 136.9 | 86309.7 / 3.39 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 162.3 | 66.29 | 113.48 | 17.859 | 122.9 | 77460.1 / 4.02 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 148.0 | 63.19 | 103.45 | 18.009 | 125.9 | 73838.3 / 4.18 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.0 | 20.96 | 27.02 | 17.805 | 181.4 | 86109.7 / 3.28 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.3 | 22.3 | 59.91 | 13.359 | 194.5 | 79518.3 / 3.29 | - | - | - | - | - |
| `honk_vless_vision` | 87.7 | 62.53 | 65.62 | 23.968 | 151.8 | 81491.7 / 3.43 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 148.6 | 66.09 | 110.8 | 17.471 | 136.0 | 76328.1 / 4.11 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 134.9 | 62.97 | 99.32 | 16.639 | 138.4 | 72583.1 / 4.24 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.9 | 20.91 | 27.2 | 17.495 | 179.3 | 84555.0 / 3.31 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.7 | 22.38 | 60.25 | 13.3 | 194.6 | 77581.5 / 3.36 | - | - | - | - | - |
| `honk_ss_aead` | 88.9 | 56.35 | 62.27 | 29.005 | 137.2 | 82334.8 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 134.5 | 65.18 | 90.35 | 17.143 | 124.1 | 77527.4 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 119.3 | 61.82 | 80.0 | 17.43 | 123.4 | 74493.1 / 4.02 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.5 | 19.25 | 22.24 | 27.76 | 149.2 | 85342.5 / 3.31 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 22.7 | 20.83 | 58.3 | 18.531 | 182.6 | 78816.4 / 3.33 | - | - | - | - | - |
| `honk_ss_2022` | 88.2 | 52.49 | 53.2 | 30.533 | 136.2 | 83567.5 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 147.3 | 66.08 | 90.41 | 19.433 | 124.1 | 76934.6 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 132.3 | 63.45 | 81.52 | 19.126 | 127.6 | 72958.4 / 4.08 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.0 | 19.17 | 23.11 | 30.952 | 138.7 | 84409.1 / 3.39 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.8 | 20.72 | 58.27 | 18.486 | 184.0 | 78358.4 / 3.34 | - | - | - | - | - |
| `honk_snell_v6` | 114.1 | 50.27 | 54.54 | 22.335 | 147.7 | 63481.4 / 4.22 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 145.9 | 65.97 | 86.72 | 15.497 | 177.8 | 59262.0 / 5.28 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 132.4 | 63.32 | 77.86 | 15.282 | 178.0 | 56728.5 / 5.53 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.1 | 19.27 | 23.62 | 21.189 | 155.2 | 60505.2 / 4.63 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.5 | 20.68 | 58.16 | 13.999 | 182.2 | 56603.3 / 4.91 | - | - | - | - | - |
| `honk_hy2` | 87.4 | 57.7 | 79.12 | 6.319 | 118.3 | 76055.4 / 3.56 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 152.1 | 68.7 | 113.0 | 3.592 | 126.1 | 67595.3 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 121.6 | 65.72 | 100.83 | 3.585 | 129.3 | 65194.0 / 4.0 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.7 | 22.02 | 44.14 | 3.452 | 118.4 | 75185.9 / 3.29 | - | - | - | - | - |
| `concord_tun_system_hy2` | 26.0 | 23.19 | 79.05 | 2.998 | 130.0 | 67621.2 / 3.49 | - | - | - | - | - |
| `honk_trojan` | 88.6 | 54.18 | 54.23 | 29.862 | 137.3 | 86533.8 / 3.38 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 136.7 | 65.61 | 112.67 | 18.364 | 124.6 | 78473.1 / 3.95 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 120.8 | 61.84 | 101.06 | 18.503 | 126.0 | 74684.6 / 4.16 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.5 | 21.05 | 26.66 | 18.54 | 182.1 | 86769.1 / 3.28 | - | - | - | - | - |
| `concord_tun_system_trojan` | 23.5 | 22.25 | 59.62 | 13.727 | 194.9 | 79905.9 / 3.28 | - | - | - | - | - |
| `honk_vmess` | 91.2 | 47.15 | 56.62 | 20.053 | 138.7 | 80855.2 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 145.7 | 65.15 | 112.02 | 17.118 | 117.7 | 76177.8 / 4.0 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 131.9 | 61.74 | 98.27 | 16.823 | 118.8 | 72755.2 / 4.17 | - | - | - | - | - |
| `honk_anytls` | 102.4 | 47.93 | 64.93 | 22.923 | 158.8 | 85484.4 / 3.38 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 147.3 | 66.67 | 94.95 | 18.474 | 143.6 | 71373.1 / 4.33 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 149.7 | 62.85 | 84.62 | 17.362 | 145.7 | 67982.3 / 4.55 | - | - | - | - | - |
| `honk_tuic` | 86.0 | 47.62 | 80.34 | 5.366 | 112.0 | 77990.6 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 148.4 | 67.86 | 110.18 | 3.528 | 126.2 | 68137.3 / 3.81 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 147.8 | 65.5 | 101.45 | 3.547 | 127.8 | 65261.1 / 3.99 | - | - | - | - | - |
| `honk_naive` | 103.1 | 53.56 | 58.84 | 13.468 | 135.7 | 84518.1 / 2.86 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 91.3 | 50.45 | 50.68 | 14.218 | 159.5 | 83125.0 / 3.26 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 103.1 | 51.78 | 207.86 | 4.492 | 75.2 | 73523.7 / 3.75 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 126.74G / 190.5k / 50.3M | 63.24G / 119.3k / 115.7M | 63.05G / 112.1k / 86.2M | 60.66G / 122.9k / 27.9M | 51.90G / 121.8k / 48.1M |
| **VLESS+TLS** | 29.50G / 86.3k / 60.8M | 17.86G / 77.5k / 113.5M | 18.01G / 73.8k / 103.5M | 17.80G / 86.1k / 27.0M | 13.36G / 79.5k / 59.9M |
| **VLESS+Vision** | 23.97G / 81.5k / 65.6M | 17.47G / 76.3k / 110.8M | 16.64G / 72.6k / 99.3M | 17.50G / 84.6k / 27.2M | 13.30G / 77.6k / 60.2M |
| **SS AEAD** | 29.00G / 82.3k / 62.3M | 17.14G / 77.5k / 90.3M | 17.43G / 74.5k / 80.0M | 27.76G / 85.3k / 22.2M | 18.53G / 78.8k / 58.3M |
| **SS-2022** | 30.53G / 83.6k / 53.2M | 19.43G / 76.9k / 90.4M | 19.13G / 73.0k / 81.5M | 30.95G / 84.4k / 23.1M | 18.49G / 78.4k / 58.3M |
| **Snell v6** | 22.34G / 63.5k / 54.5M | 15.50G / 59.3k / 86.7M | 15.28G / 56.7k / 77.9M | 21.19G / 60.5k / 23.6M | 14.00G / 56.6k / 58.2M |
| **Hysteria2** | 6.32G / 76.1k / 79.1M | 3.59G / 67.6k / 113.0M | 3.58G / 65.2k / 100.8M | 3.45G / 75.2k / 44.1M | 3.00G / 67.6k / 79.0M |
| **Trojan+TLS** | 29.86G / 86.5k / 54.2M | 18.36G / 78.5k / 112.7M | 18.50G / 74.7k / 101.1M | 18.54G / 86.8k / 26.7M | 13.73G / 79.9k / 59.6M |
| **VMess** | 20.05G / 80.9k / 56.6M | 17.12G / 76.2k / 112.0M | 16.82G / 72.8k / 98.3M | - | - |
| **AnyTLS** | 22.92G / 85.5k / 64.9M | 18.47G / 71.4k / 95.0M | 17.36G / 68.0k / 84.6M | - | - |
| **TUIC** | 5.37G / 78.0k / 80.3M | 3.53G / 68.1k / 110.2M | 3.55G / 65.3k / 101.5M | - | - |
| **Naive** | 13.47G / 84.5k / 58.8M | - | - | - | - |
| **TrustTunnel H2** | 14.22G / 83.1k / 50.7M | - | - | - | - |
| **TrustTunnel H3** | 4.49G / 73.5k / 207.9M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +100.4% (honk better) | +59.7% (honk better) | -56.6% (honk better) |
| Direct (honk eBPF vs honk TUN) | +239.9% (honk better) | +57.2% (honk better) | -47.6% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +1.8% (honk better) | +4.8% (honk better) | +55.0% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -40.9% (sing-box better) | +8.1% (honk better) | +11.3% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | -1.0% (sing-box better) | +9.1% (honk better) | -54.4% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +95.8% (honk better) | +61.7% (honk better) | -59.2% (honk better) |
| Direct (honk TUN vs concord TUN system) | -28.1% (concord better) | -0.5% (concord better) | +99.5% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +101.0% (honk better) | +70.0% (honk better) | -41.7% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +65.2% (honk better) | +11.4% (honk better) | -46.4% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +63.8% (honk better) | +16.9% (honk better) | -41.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +37.2% (honk better) | +6.8% (honk better) | -40.8% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +44.0% (honk better) | +12.3% (honk better) | -33.9% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +69.2% (honk better) | +6.2% (honk better) | -31.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +66.4% (honk better) | +10.5% (honk better) | -22.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +57.1% (honk better) | +8.6% (honk better) | -41.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +59.6% (honk better) | +14.5% (honk better) | -34.7% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +44.1% (honk better) | +7.1% (honk better) | -37.1% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +46.2% (honk better) | +11.9% (honk better) | -30.0% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +75.9% (honk better) | +12.5% (honk better) | -30.0% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +76.3% (honk better) | +16.7% (honk better) | -21.5% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +108.9% (honk better) | +55.0% (honk better) | +79.9% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +144.2% (honk better) | +56.3% (honk better) | +4.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +65.7% (honk better) | +0.2% (honk better) | +125.0% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +120.8% (honk better) | +8.5% (honk better) | +1.5% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +37.0% (honk better) | -3.6% (concord better) | +141.2% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +80.2% (honk better) | +5.0% (honk better) | +8.9% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +4.5% (honk better) | -3.5% (concord better) | +180.0% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +56.5% (honk better) | +4.5% (honk better) | +6.8% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -1.4% (concord better) | -1.0% (concord better) | +130.2% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +65.2% (honk better) | +6.6% (honk better) | -8.7% (honk better) |
| Snell v6 (honk eBPF vs concord TProxy) | +5.4% (honk better) | +4.9% (honk better) | +130.9% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +59.5% (honk better) | +12.2% (honk better) | -6.2% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +83.1% (honk better) | +1.2% (honk better) | +79.2% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +110.8% (honk better) | +12.5% (honk better) | +0.1% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 159
  bar [126.736, 37.291, 62.413, 61.734, 63.242, 63.045, 19.042, 60.662, 51.896, 29.502, 17.859, 18.009, 17.805, 13.359, 23.968, 17.471, 16.639, 17.495, 13.3, 29.005, 17.143, 17.43, 27.76, 18.531, 30.533, 19.433, 19.126, 30.952, 18.486, 22.335, 15.497, 15.282, 21.189, 13.999, 6.319, 3.592, 3.585, 3.452, 2.998, 29.862, 18.364, 18.503, 18.54, 13.727, 20.053, 17.118, 16.823, 22.923, 18.474, 17.362, 5.366, 3.528, 3.547, 13.468, 14.218, 4.492]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 294
  bar [50.27, 95.93, 39.34, 43.32, 115.74, 86.21, 235.22, 27.95, 48.08, 60.8, 113.48, 103.45, 27.02, 59.91, 65.62, 110.8, 99.32, 27.2, 60.25, 62.27, 90.35, 80.0, 22.24, 58.3, 53.2, 90.41, 81.52, 23.11, 58.27, 54.54, 86.72, 77.86, 23.62, 58.16, 79.12, 113.0, 100.83, 44.14, 79.05, 54.23, 112.67, 101.06, 26.66, 59.62, 56.62, 112.02, 98.27, 64.93, 94.95, 84.62, 80.34, 110.18, 101.45, 58.84, 50.68, 207.86]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 228600
  bar [190500.3, 121218.6, 122270.9, 128767.1, 119253.7, 112087.7, 74975.3, 122926.9, 121843.9, 86309.7, 77460.1, 73838.3, 86109.7, 79518.3, 81491.7, 76328.1, 72583.1, 84555.0, 77581.5, 82334.8, 77527.4, 74493.1, 85342.5, 78816.4, 83567.5, 76934.6, 72958.4, 84409.1, 78358.4, 63481.4, 59262.0, 56728.5, 60505.2, 56603.3, 76055.4, 67595.3, 65194.0, 75185.9, 67621.2, 86533.8, 78473.1, 74684.6, 86769.1, 79905.9, 80855.2, 76177.8, 72755.2, 85484.4, 71373.1, 67982.3, 77990.6, 68137.3, 65261.1, 84518.1, 83125.0, 73523.7]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1506 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2673 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3545, `ns_proxy.Tcp.RetransSegs` 8 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1290, `ns_proxy.Tcp.RetransSegs` 34319 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 94 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1404, `ns_proxy.Tcp.RetransSegs` 41259, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 230 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 763, `ns_proxy.Tcp.RetransSegs` 4588 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 896, `ns_proxy.Tcp.RetransSegs` 33345, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 187 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1963 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 46, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1025, `ns_proxy.Tcp.RetransSegs` 28521, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 213, `ns_proxy.Tcp.RetransSegs` 227 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5593, `ns_proxy.Tcp.RetransSegs` 1010, `ns_upstream.Tcp.RetransSegs` 18 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 408 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6976, `ns_proxy.Tcp.RetransSegs` 1375, `ns_upstream.Tcp.RetransSegs` 4457 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 732 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3343, `ns_proxy.Tcp.RetransSegs` 1195, `ns_upstream.Tcp.RetransSegs` 6015, `ns_upstream.TcpExt.PruneCalled` 8 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4380, `ns_proxy.Tcp.RetransSegs` 152, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5974, `ns_proxy.Tcp.RetransSegs` 66, `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 12 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5579, `ns_proxy.Tcp.RetransSegs` 305, `ns_upstream.Tcp.RetransSegs` 63 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 6, `ns_upstream.Tcp.RetransSegs` 508 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7154, `ns_proxy.Tcp.RetransSegs` 1249, `ns_upstream.Tcp.RetransSegs` 5026, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 441 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2636, `ns_proxy.Tcp.RetransSegs` 1429, `ns_upstream.Tcp.RetransSegs` 5093 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3102, `ns_proxy.Tcp.RetransSegs` 192, `ns_upstream.Tcp.RetransSegs` 54 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 109 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2952, `ns_proxy.Tcp.RetransSegs` 59, `ns_upstream.Tcp.RetransSegs` 17 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5324, `ns_proxy.Tcp.RetransSegs` 703, `ns_upstream.Tcp.RetransSegs` 36 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 317 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3292, `ns_proxy.Tcp.RetransSegs` 1227, `ns_upstream.Tcp.RetransSegs` 6466 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 222 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1960, `ns_proxy.Tcp.RetransSegs` 960, `ns_upstream.Tcp.RetransSegs` 6228 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4483, `ns_proxy.Tcp.RetransSegs` 826, `ns_upstream.Tcp.RetransSegs` 29 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 30 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6821, `ns_proxy.Tcp.RetransSegs` 75, `ns_upstream.Tcp.RetransSegs` 21 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5786, `ns_proxy.Tcp.RetransSegs` 959, `ns_upstream.Tcp.RetransSegs` 41 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 190 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6698, `ns_proxy.Tcp.RetransSegs` 1199, `ns_upstream.Tcp.RetransSegs` 2577 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 21, `ns_upstream.TcpExt.PruneCalled` 11 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3496, `ns_proxy.Tcp.RetransSegs` 3075, `ns_upstream.Tcp.RetransSegs` 3562, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 7, `ns_upstream.Tcp.RetransSegs` 29 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6487, `ns_proxy.Tcp.RetransSegs` 1588, `ns_upstream.Tcp.RetransSegs` 35 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 689, `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6311, `ns_proxy.Tcp.RetransSegs` 109, `ns_upstream.Tcp.RetransSegs` 21 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5147, `ns_proxy.Tcp.RetransSegs` 1430, `ns_upstream.Tcp.RetransSegs` 11 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5829, `ns_proxy.Tcp.RetransSegs` 384, `ns_upstream.Tcp.RetransSegs` 46 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3474, `ns_proxy.Tcp.RetransSegs` 266, `ns_upstream.Tcp.RetransSegs` 64 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 5 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6116, `ns_proxy.Tcp.RetransSegs` 744, `ns_upstream.Tcp.RetransSegs` 42 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 641 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6007, `ns_proxy.Tcp.RetransSegs` 131, `ns_upstream.Tcp.RetransSegs` 37 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 279, `ns_upstream.Tcp.RetransSegs` 7 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4368 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 466, `ns_upstream.Tcp.RetransSegs` 4 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1587 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 477, `ns_upstream.Tcp.RetransSegs` 28 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5857, `ns_proxy.Tcp.RetransSegs` 945, `ns_upstream.Tcp.RetransSegs` 43 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 294 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6675, `ns_proxy.Tcp.RetransSegs` 1937, `ns_upstream.Tcp.RetransSegs` 6278 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 589 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3002, `ns_proxy.Tcp.RetransSegs` 1277, `ns_upstream.Tcp.RetransSegs` 7012 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4610, `ns_proxy.Tcp.RetransSegs` 125, `ns_upstream.Tcp.RetransSegs` 32 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2609, `ns_proxy.Tcp.RetransSegs` 81, `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_vmess` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 1011 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3581, `ns_proxy.Tcp.RetransSegs` 580, `ns_upstream.Tcp.RetransSegs` 553 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 342 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7473, `ns_proxy.Tcp.RetransSegs` 1162, `ns_upstream.Tcp.RetransSegs` 7695 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 379 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3120, `ns_proxy.Tcp.RetransSegs` 1326, `ns_upstream.Tcp.RetransSegs` 6527, `ns_upstream.TcpExt.PruneCalled` 11 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 404 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5931, `ns_proxy.Tcp.RetransSegs` 958, `ns_upstream.Tcp.RetransSegs` 35 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 44 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7793, `ns_proxy.Tcp.RetransSegs` 2109, `ns_upstream.Tcp.RetransSegs` 379 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3269, `ns_proxy.Tcp.RetransSegs` 1470, `ns_upstream.Tcp.RetransSegs` 293 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 628, `ns_upstream.Tcp.RetransSegs` 189 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3689 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 55 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 550, `ns_upstream.Tcp.RetransSegs` 25 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1014, `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4101, `ns_upstream.Tcp.RetransSegs` 81 |
