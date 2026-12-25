# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `49.12 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 86.4 | 43.36 | 53.37 | 134.437 | 0.1 | 188279.7 / 2.75 | 27602.2 | 369290.2 / 0.141 | 0.1 | 95101.4 (0.802) | 44.39 |
| `honk_tun_direct` | 36.8 | 43.48 | 96.24 | 54.63 | 156.8 | 124869.6 / 3.81 | 28448.6 | 146087.1 / 0.351 | 107.9 | 69468.2 (0.985) | 71.5 |
| `honk_tun_redirect_direct` | 66.2 | 43.25 | 48.29 | 71.079 | 79.9 | 126939.3 / 2.4 | 20795.2 | 141364.3 / 0.375 | 105.2 | 80041.5 (0.502) | 48.29 |
| `honk_tproxy_direct` | 38.5 | 40.14 | 51.58 | 65.681 | 73.0 | 131112.6 / 2.33 | 19641.5 | 140402.2 / 0.327 | 87.7 | 79589.5 (0.462) | 50.82 |
| `singbox_ebpf_socket_assign_direct` | 146.6 | 65.41 | 114.88 | 67.984 | 82.3 | 122063.8 / 2.96 | 7892.3 | 78881.2 / 0.926 | 158.4 | 37048.9 (1.113) | 106.66 |
| `singbox_tun_go_direct` | 163.3 | 62.21 | 85.11 | 67.48 | 85.4 | 114009.6 / 2.96 | 6535.2 | 95281.9 / 0.412 | 56.6 | 36168.7 (0.788) | 85.11 |
| `singbox_tun_go_pure_direct` | 51.1 | 61.3 | 234.78 | 20.277 | 101.3 | 76272.6 / 2.47 | 8719.9 | 108818.4 / 0.276 | 56.3 | 68455.3 (0.827) | 89.85 |
| `concord_tproxy_direct` | 23.7 | 17.33 | 19.01 | 64.64 | 77.3 | 123406.9 / 2.48 | 11377.9 | 138262.3 / 0.315 | 101.8 | 70182.7 (0.594) | 19.01 |
| `concord_tun_system_direct` | 23.6 | 18.86 | 47.63 | 53.161 | 157.8 | 120719.8 / 3.57 | 19845.9 | 131287.2 / 0.431 | 104.3 | 65365.5 (0.699) | 24.64 |
| `honk_vless_tls` | 110.9 | 48.97 | 61.49 | 25.366 | 135.6 | 86856.5 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 154.3 | 66.72 | 110.78 | 17.213 | 123.7 | 76924.0 / 4.05 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 137.8 | 62.89 | 100.66 | 16.288 | 127.5 | 72296.8 / 4.31 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 25.5 | 20.91 | 27.23 | 16.445 | 178.5 | 85613.9 / 3.27 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.9 | 22.4 | 59.56 | 11.941 | 192.8 | 78287.2 / 3.34 | - | - | - | - | - |
| `honk_vless_vision` | 96.6 | 49.15 | 64.41 | 25.626 | 136.4 | 86664.9 / 3.39 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 151.0 | 66.64 | 109.03 | 16.977 | 134.9 | 76971.8 / 4.07 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 120.9 | 62.55 | 103.62 | 16.053 | 138.6 | 72792.0 / 4.23 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 24.1 | 20.5 | 26.6 | 16.975 | 178.5 | 84894.8 / 3.25 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 25.0 | 22.28 | 60.23 | 12.359 | 193.2 | 78805.7 / 3.33 | - | - | - | - | - |
| `honk_ss_aead` | 85.7 | 46.08 | 57.56 | 28.644 | 135.7 | 85948.5 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 135.4 | 66.12 | 89.23 | 17.328 | 126.1 | 78367.4 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 137.1 | 62.63 | 80.69 | 16.962 | 120.5 | 75037.1 / 4.08 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.6 | 19.2 | 22.54 | 27.853 | 149.7 | 86116.9 / 3.36 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.2 | 20.87 | 58.41 | 17.747 | 183.4 | 78718.5 / 3.32 | - | - | - | - | - |
| `honk_ss_2022` | 85.4 | 46.25 | 69.55 | 28.619 | 135.2 | 85348.8 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 150.8 | 65.44 | 89.79 | 19.172 | 124.5 | 77843.9 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 122.2 | 62.75 | 81.45 | 18.881 | 126.2 | 73723.4 / 4.09 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.9 | 19.38 | 23.3 | 30.358 | 139.1 | 86777.6 / 3.24 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 24.1 | 20.73 | 58.29 | 18.055 | 183.2 | 80005.9 / 3.27 | - | - | - | - | - |
| `honk_snell_v6` | 84.6 | 46.19 | 63.78 | 22.66 | 148.4 | 65352.2 / 4.11 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 134.9 | 66.53 | 87.32 | 15.356 | 176.8 | 60231.7 / 5.09 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 131.5 | 62.4 | 77.15 | 15.261 | 177.6 | 57628.9 / 5.34 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.2 | 19.18 | 23.51 | 21.098 | 155.7 | 61297.3 / 4.56 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 24.0 | 20.5 | 57.8 | 14.242 | 182.5 | 58000.6 / 4.67 | - | - | - | - | - |
| `honk_hy2` | 90.8 | 47.64 | 85.58 | 6.225 | 117.9 | 76801.6 / 3.38 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 164.2 | 68.95 | 115.48 | 3.697 | 125.3 | 67606.5 / 3.98 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 148.5 | 65.24 | 101.4 | 3.521 | 124.0 | 66220.8 / 4.01 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.9 | 22.05 | 44.33 | 3.538 | 118.3 | 76586.0 / 3.34 | - | - | - | - | - |
| `concord_tun_system_hy2` | 24.9 | 23.12 | 79.2 | 3.078 | 129.5 | 68448.5 / 3.54 | - | - | - | - | - |
| `honk_trojan` | 83.4 | 48.02 | 62.78 | 29.71 | 136.5 | 89366.9 / 3.36 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 148.2 | 66.48 | 107.2 | 18.079 | 123.4 | 79454.4 / 3.94 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 120.4 | 63.05 | 99.87 | 17.54 | 125.3 | 74958.7 / 4.13 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.6 | 21.12 | 27.0 | 17.557 | 180.5 | 86682.9 / 3.23 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.8 | 22.43 | 59.72 | 13.07 | 195.0 | 80996.1 / 3.24 | - | - | - | - | - |
| `honk_vmess` | 97.2 | 47.22 | 64.54 | 19.788 | 140.9 | 83223.1 / 3.22 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 148.6 | 65.54 | 106.32 | 16.237 | 116.7 | 76296.0 / 3.93 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 135.1 | 62.38 | 92.79 | 15.257 | 120.7 | 71855.6 / 4.26 | - | - | - | - | - |
| `honk_anytls` | 94.0 | 49.14 | 70.36 | 20.227 | 137.0 | 87856.5 / 2.92 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 147.3 | 66.01 | 93.59 | 18.746 | 142.2 | 73133.8 / 4.22 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 133.3 | 62.75 | 84.83 | 17.93 | 145.7 | 70026.5 / 4.5 | - | - | - | - | - |
| `honk_tuic` | 82.4 | 48.19 | 87.54 | 5.46 | 108.6 | 80427.3 / 3.13 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 149.1 | 67.84 | 109.99 | 3.506 | 125.3 | 68461.6 / 3.81 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 121.5 | 64.42 | 98.64 | 3.558 | 126.7 | 67098.2 / 3.86 | - | - | - | - | - |
| `honk_naive` | 100.6 | 49.39 | 64.11 | 14.19 | 133.3 | 90475.4 / 2.64 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 92.4 | 48.48 | 56.57 | 15.0 | 157.1 | 87930.4 / 3.05 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 84.9 | 45.84 | 131.05 | 4.601 | 70.1 | 76230.8 / 3.6 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 134.44G / 188.3k / 53.4M | 67.98G / 122.1k / 114.9M | 67.48G / 114.0k / 85.1M | 64.64G / 123.4k / 19.0M | 53.16G / 120.7k / 47.6M |
| **VLESS+TLS** | 25.37G / 86.9k / 61.5M | 17.21G / 76.9k / 110.8M | 16.29G / 72.3k / 100.7M | 16.45G / 85.6k / 27.2M | 11.94G / 78.3k / 59.6M |
| **VLESS+Vision** | 25.63G / 86.7k / 64.4M | 16.98G / 77.0k / 109.0M | 16.05G / 72.8k / 103.6M | 16.98G / 84.9k / 26.6M | 12.36G / 78.8k / 60.2M |
| **SS AEAD** | 28.64G / 85.9k / 57.6M | 17.33G / 78.4k / 89.2M | 16.96G / 75.0k / 80.7M | 27.85G / 86.1k / 22.5M | 17.75G / 78.7k / 58.4M |
| **SS-2022** | 28.62G / 85.3k / 69.5M | 19.17G / 77.8k / 89.8M | 18.88G / 73.7k / 81.5M | 30.36G / 86.8k / 23.3M | 18.05G / 80.0k / 58.3M |
| **Snell v6** | 22.66G / 65.4k / 63.8M | 15.36G / 60.2k / 87.3M | 15.26G / 57.6k / 77.2M | 21.10G / 61.3k / 23.5M | 14.24G / 58.0k / 57.8M |
| **Hysteria2** | 6.22G / 76.8k / 85.6M | 3.70G / 67.6k / 115.5M | 3.52G / 66.2k / 101.4M | 3.54G / 76.6k / 44.3M | 3.08G / 68.4k / 79.2M |
| **Trojan+TLS** | 29.71G / 89.4k / 62.8M | 18.08G / 79.5k / 107.2M | 17.54G / 75.0k / 99.9M | 17.56G / 86.7k / 27.0M | 13.07G / 81.0k / 59.7M |
| **VMess** | 19.79G / 83.2k / 64.5M | 16.24G / 76.3k / 106.3M | 15.26G / 71.9k / 92.8M | - | - |
| **AnyTLS** | 20.23G / 87.9k / 70.4M | 18.75G / 73.1k / 93.6M | 17.93G / 70.0k / 84.8M | - | - |
| **TUIC** | 5.46G / 80.4k / 87.5M | 3.51G / 68.5k / 110.0M | 3.56G / 67.1k / 98.6M | - | - |
| **Naive** | 14.19G / 90.5k / 64.1M | - | - | - | - |
| **TrustTunnel H2** | 15.00G / 87.9k / 56.6M | - | - | - | - |
| **TrustTunnel H3** | 4.60G / 76.2k / 131.1M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +97.7% (honk better) | +54.2% (honk better) | -53.5% (honk better) |
| Direct (honk eBPF vs honk TUN) | +146.1% (honk better) | +50.8% (honk better) | -44.5% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +1.6% (honk better) | +6.2% (honk better) | +171.3% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -19.0% (sing-box better) | +9.5% (honk better) | +13.1% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +5.3% (honk better) | +11.3% (honk better) | -43.3% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +169.4% (honk better) | +63.7% (honk better) | -59.0% (honk better) |
| Direct (honk TUN vs concord TUN system) | +2.8% (honk better) | +3.4% (honk better) | +102.1% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +99.2% (honk better) | +65.1% (honk better) | -37.3% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +47.4% (honk better) | +12.9% (honk better) | -44.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +55.7% (honk better) | +20.1% (honk better) | -38.9% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +50.9% (honk better) | +12.6% (honk better) | -40.9% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +59.6% (honk better) | +19.1% (honk better) | -37.8% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +65.3% (honk better) | +9.7% (honk better) | -35.5% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +68.9% (honk better) | +14.5% (honk better) | -28.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +49.3% (honk better) | +9.6% (honk better) | -22.5% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +51.6% (honk better) | +15.8% (honk better) | -14.6% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +47.6% (honk better) | +8.5% (honk better) | -27.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +48.5% (honk better) | +13.4% (honk better) | -17.3% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +68.4% (honk better) | +13.6% (honk better) | -25.9% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +76.8% (honk better) | +16.0% (honk better) | -15.6% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +108.0% (honk better) | +52.6% (honk better) | +180.7% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +152.9% (honk better) | +56.0% (honk better) | +12.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +54.2% (honk better) | +1.5% (honk better) | +125.8% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +112.4% (honk better) | +10.9% (honk better) | +3.2% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +51.0% (honk better) | +2.1% (honk better) | +142.1% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +107.3% (honk better) | +10.0% (honk better) | +6.9% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +2.8% (honk better) | -0.2% (concord better) | +155.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +61.4% (honk better) | +9.2% (honk better) | -1.5% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -5.7% (concord better) | -1.6% (concord better) | +198.5% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +58.5% (honk better) | +6.7% (honk better) | +19.3% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +7.4% (honk better) | +6.6% (honk better) | +171.3% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +59.1% (honk better) | +12.7% (honk better) | +10.3% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +75.9% (honk better) | +0.3% (honk better) | +93.1% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +102.2% (honk better) | +12.2% (honk better) | +8.1% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 169
  bar [134.437, 54.63, 71.079, 65.681, 67.984, 67.48, 20.277, 64.64, 53.161, 25.366, 17.213, 16.288, 16.445, 11.941, 25.626, 16.977, 16.053, 16.975, 12.359, 28.644, 17.328, 16.962, 27.853, 17.747, 28.619, 19.172, 18.881, 30.358, 18.055, 22.66, 15.356, 15.261, 21.098, 14.242, 6.225, 3.697, 3.521, 3.538, 3.078, 29.71, 18.079, 17.54, 17.557, 13.07, 19.788, 16.237, 15.257, 20.227, 18.746, 17.93, 5.46, 3.506, 3.558, 14.19, 15.0, 4.601]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 293
  bar [53.37, 96.24, 48.29, 51.58, 114.88, 85.11, 234.78, 19.01, 47.63, 61.49, 110.78, 100.66, 27.23, 59.56, 64.41, 109.03, 103.62, 26.6, 60.23, 57.56, 89.23, 80.69, 22.54, 58.41, 69.55, 89.79, 81.45, 23.3, 58.29, 63.78, 87.32, 77.15, 23.51, 57.8, 85.58, 115.48, 101.4, 44.33, 79.2, 62.78, 107.2, 99.87, 27.0, 59.72, 64.54, 106.32, 92.79, 70.36, 93.59, 84.83, 87.54, 109.99, 98.64, 64.11, 56.57, 131.05]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 225935
  bar [188279.7, 124869.6, 126939.3, 131112.6, 122063.8, 114009.6, 76272.6, 123406.9, 120719.8, 86856.5, 76924.0, 72296.8, 85613.9, 78287.2, 86664.9, 76971.8, 72792.0, 84894.8, 78805.7, 85948.5, 78367.4, 75037.1, 86116.9, 78718.5, 85348.8, 77843.9, 73723.4, 86777.6, 80005.9, 65352.2, 60231.7, 57628.9, 61297.3, 58000.6, 76801.6, 67606.5, 66220.8, 76586.0, 68448.5, 89366.9, 79454.4, 74958.7, 86682.9, 80996.1, 83223.1, 76296.0, 71855.6, 87856.5, 73133.8, 70026.5, 80427.3, 68461.6, 67098.2, 90475.4, 87930.4, 76230.8]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 40816 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 555 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 288, `ns_proxy.Tcp.RetransSegs` 8 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 45 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1102, `ns_proxy.Tcp.RetransSegs` 20383, `ns_upstream.TcpExt.PruneCalled` 2 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 49 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1146, `ns_proxy.Tcp.RetransSegs` 50224, `ns_upstream.TcpExt.PruneCalled` 7 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 249 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 728, `ns_proxy.Tcp.RetransSegs` 4775 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1492 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 916, `ns_proxy.Tcp.RetransSegs` 25359, `ns_upstream.TcpExt.PruneCalled` 8 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 193 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1447 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 645 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1111, `ns_proxy.Tcp.RetransSegs` 15809, `ns_upstream.TcpExt.PruneCalled` 6 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1125 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 133, `ns_proxy.Tcp.RetransSegs` 6 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5550, `ns_proxy.Tcp.RetransSegs` 1209, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 407 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6710, `ns_proxy.Tcp.RetransSegs` 1374, `ns_upstream.Tcp.RetransSegs` 5449 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 392 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3188, `ns_proxy.Tcp.RetransSegs` 3230, `ns_upstream.Tcp.RetransSegs` 5345 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3200, `ns_proxy.Tcp.RetransSegs` 183, `ns_upstream.Tcp.RetransSegs` 49 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 152 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3468, `ns_proxy.Tcp.RetransSegs` 84, `ns_upstream.Tcp.RetransSegs` 17 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5391, `ns_proxy.Tcp.RetransSegs` 1425, `ns_upstream.Tcp.RetransSegs` 37 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 345 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7452, `ns_proxy.Tcp.RetransSegs` 1908, `ns_upstream.Tcp.RetransSegs` 5848 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 259 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2832, `ns_proxy.Tcp.RetransSegs` 1823, `ns_upstream.Tcp.RetransSegs` 3420 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2273, `ns_proxy.Tcp.RetransSegs` 232, `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2498, `ns_proxy.Tcp.RetransSegs` 80, `ns_upstream.Tcp.RetransSegs` 75 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5732, `ns_proxy.Tcp.RetransSegs` 610, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 208 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3516, `ns_proxy.Tcp.RetransSegs` 2055, `ns_upstream.Tcp.RetransSegs` 6501 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 45, `ns_upstream.Tcp.RetransSegs` 259 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2002, `ns_proxy.Tcp.RetransSegs` 889, `ns_upstream.Tcp.RetransSegs` 4075, `ns_upstream.TcpExt.PruneCalled` 12 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 15, `ns_upstream.Tcp.RetransSegs` 17 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4489, `ns_proxy.Tcp.RetransSegs` 807, `ns_upstream.Tcp.RetransSegs` 34 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1152, `ns_upstream.Tcp.RetransSegs` 32 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6530, `ns_proxy.Tcp.RetransSegs` 49, `ns_upstream.Tcp.RetransSegs` 33 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5437, `ns_proxy.Tcp.RetransSegs` 910, `ns_upstream.Tcp.RetransSegs` 15 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 147 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6097, `ns_proxy.Tcp.RetransSegs` 1937, `ns_upstream.Tcp.RetransSegs` 3530 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 99, `ns_upstream.Tcp.RetransSegs` 153 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3570, `ns_proxy.Tcp.RetransSegs` 2451, `ns_upstream.Tcp.RetransSegs` 3658 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 33, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6569, `ns_proxy.Tcp.RetransSegs` 1530, `ns_upstream.Tcp.RetransSegs` 42 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4347, `ns_proxy.Tcp.RetransSegs` 86, `ns_upstream.Tcp.RetransSegs` 30 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5011, `ns_proxy.Tcp.RetransSegs` 949, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5909, `ns_proxy.Tcp.RetransSegs` 260, `ns_upstream.Tcp.RetransSegs` 74 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3696, `ns_proxy.Tcp.RetransSegs` 264, `ns_upstream.Tcp.RetransSegs` 53 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5288, `ns_proxy.Tcp.RetransSegs` 663, `ns_upstream.Tcp.RetransSegs` 17 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 22 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4332, `ns_proxy.Tcp.RetransSegs` 145, `ns_upstream.Tcp.RetransSegs` 43 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 296, `ns_upstream.Tcp.RetransSegs` 8 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3849 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1 |
| `singbox_tun_go_hy2` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 385, `ns_upstream.Tcp.RetransSegs` 24 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1784 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 125 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5817, `ns_proxy.Tcp.RetransSegs` 1052, `ns_upstream.Tcp.RetransSegs` 26 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 267 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7254, `ns_proxy.Tcp.RetransSegs` 1289, `ns_upstream.Tcp.RetransSegs` 4798 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 315 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3123, `ns_proxy.Tcp.RetransSegs` 1146, `ns_upstream.Tcp.RetransSegs` 6280, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4719, `ns_proxy.Tcp.RetransSegs` 157, `ns_upstream.Tcp.RetransSegs` 18 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3738, `ns_proxy.Tcp.RetransSegs` 57, `ns_upstream.Tcp.RetransSegs` 23 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 681 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3299, `ns_proxy.Tcp.RetransSegs` 453, `ns_upstream.Tcp.RetransSegs` 315 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 459 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7159, `ns_proxy.Tcp.RetransSegs` 877, `ns_upstream.Tcp.RetransSegs` 5677, `ns_upstream.TcpExt.PruneCalled` 11 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 309 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3601, `ns_proxy.Tcp.RetransSegs` 1079, `ns_upstream.Tcp.RetransSegs` 4756, `ns_upstream.TcpExt.PruneCalled` 24 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 17 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5349, `ns_proxy.Tcp.RetransSegs` 930, `ns_upstream.Tcp.RetransSegs` 18 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 32 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7476, `ns_proxy.Tcp.RetransSegs` 2751, `ns_upstream.Tcp.RetransSegs` 299 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2532, `ns_proxy.Tcp.RetransSegs` 1386, `ns_upstream.Tcp.RetransSegs` 226 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 312, `ns_upstream.Tcp.RetransSegs` 373 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3826 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 150 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 10 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 263, `ns_upstream.Tcp.RetransSegs` 14 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 768, `ns_upstream.Tcp.RetransSegs` 16 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4464, `ns_upstream.Tcp.RetransSegs` 58 |
