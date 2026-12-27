# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `50.81 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 92.1 | 41.17 | 57.67 | 133.86 | 0.1 | 187379.3 / 2.89 | 30643.2 | 398383.2 / 0.101 | 0.1 | 94572.2 (0.81) | 42.32 |
| `honk_tun_direct` | 37.6 | 40.27 | 91.33 | 53.776 | 156.2 | 124236.6 / 3.33 | 30256.2 | 147333.2 / 0.374 | 108.6 | 68338.8 (1.018) | 61.77 |
| `honk_tun_redirect_direct` | 64.1 | 40.96 | 44.52 | 65.159 | 76.8 | 126120.6 / 2.41 | 21661.3 | 140727.1 / 0.377 | 107.9 | 81638.0 (0.489) | 44.51 |
| `honk_tproxy_direct` | 37.1 | 37.01 | 42.84 | 64.659 | 72.8 | 132611.5 / 2.3 | 23225.2 | 141213.9 / 0.314 | 88.6 | 73170.4 (0.658) | 42.59 |
| `singbox_ebpf_socket_assign_direct` | 161.7 | 65.24 | 114.53 | 63.097 | 79.7 | 119875.5 / 2.86 | 7673.9 | 77543.9 / 0.89 | 159.6 | 36477.4 (1.119) | 108.49 |
| `singbox_tun_go_direct` | 164.5 | 61.81 | 85.92 | 61.933 | 83.8 | 110976.9 / 3.04 | 6191.4 | 92088.4 / 0.811 | 56.7 | 35442.8 (0.812) | 85.92 |
| `singbox_tun_go_pure_direct` | 52.8 | 61.14 | 234.3 | 19.056 | 101.3 | 75944.4 / 2.49 | 8844.0 | 108569.0 / 0.305 | 56.2 | 66424.3 (0.831) | 89.84 |
| `concord_tproxy_direct` | 22.9 | 17.36 | 19.38 | 63.252 | 76.0 | 123536.4 / 2.46 | 11707.3 | 139648.8 / 0.315 | 105.1 | 71376.2 (0.572) | 19.38 |
| `concord_tun_system_direct` | 23.9 | 18.98 | 48.1 | 54.437 | 159.2 | 121461.7 / 3.5 | 20182.9 | 138027.7 / 0.398 | 105.9 | 68771.1 (0.694) | 24.71 |
| `honk_vless_tls` | 102.3 | 46.92 | 59.36 | 28.648 | 135.9 | 87773.9 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 148.4 | 67.57 | 107.29 | 17.842 | 123.1 | 77509.2 / 4.11 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 134.9 | 62.81 | 101.2 | 16.819 | 124.5 | 73380.9 / 4.22 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.7 | 20.96 | 26.64 | 17.859 | 180.5 | 86161.9 / 3.22 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 25.8 | 22.27 | 59.97 | 13.199 | 194.9 | 79757.1 / 3.28 | - | - | - | - | - |
| `honk_vless_vision` | 103.3 | 46.94 | 60.1 | 29.033 | 136.1 | 88029.3 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 149.2 | 66.85 | 111.39 | 17.655 | 136.2 | 76624.8 / 4.05 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 120.0 | 62.56 | 104.52 | 17.722 | 138.1 | 74197.2 / 4.1 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.2 | 21.15 | 26.81 | 18.209 | 180.1 | 84933.8 / 3.21 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.7 | 22.07 | 59.86 | 14.133 | 195.2 | 79681.6 / 3.26 | - | - | - | - | - |
| `honk_ss_aead` | 85.4 | 44.09 | 55.63 | 31.782 | 137.1 | 86678.5 / 3.25 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 146.1 | 65.69 | 87.53 | 18.531 | 124.3 | 79113.3 / 3.8 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 131.4 | 62.54 | 81.02 | 18.443 | 130.4 | 74861.3 / 3.93 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.5 | 19.19 | 22.2 | 28.529 | 151.0 | 85638.0 / 3.32 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.3 | 20.61 | 58.37 | 18.893 | 178.5 | 79506.7 / 3.24 | - | - | - | - | - |
| `honk_ss_2022` | 84.1 | 44.58 | 68.41 | 28.895 | 134.6 | 84700.1 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 148.6 | 65.7 | 92.18 | 19.544 | 124.5 | 77821.9 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 132.5 | 62.65 | 81.45 | 19.996 | 125.8 | 74134.4 / 4.02 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.8 | 19.57 | 23.4 | 32.454 | 139.8 | 85627.0 / 3.34 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.5 | 20.87 | 58.39 | 18.641 | 183.2 | 79430.5 / 3.29 | - | - | - | - | - |
| `honk_snell_v6` | 87.0 | 44.84 | 61.27 | 22.101 | 147.7 | 64181.8 / 4.2 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 147.3 | 66.63 | 86.91 | 15.344 | 178.0 | 59060.1 / 5.12 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 119.1 | 62.83 | 77.63 | 14.886 | 176.8 | 56618.1 / 5.4 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.2 | 19.12 | 23.54 | 20.038 | 154.0 | 59773.6 / 4.57 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 24.4 | 20.63 | 57.96 | 13.562 | 181.6 | 56271.1 / 4.89 | - | - | - | - | - |
| `honk_hy2` | 89.4 | 45.85 | 80.87 | 5.959 | 119.6 | 75343.5 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 153.3 | 68.25 | 111.43 | 3.527 | 127.3 | 66327.9 / 3.92 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 139.1 | 66.08 | 102.04 | 3.461 | 127.1 | 65786.2 / 3.92 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.7 | 22.14 | 44.3 | 3.405 | 119.2 | 75846.1 / 3.22 | - | - | - | - | - |
| `concord_tun_system_hy2` | 24.9 | 23.23 | 78.77 | 3.04 | 130.3 | 67702.8 / 3.54 | - | - | - | - | - |
| `honk_trojan` | 98.7 | 46.33 | 57.9 | 30.991 | 136.9 | 88444.8 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 146.5 | 66.09 | 108.41 | 18.491 | 123.5 | 79462.0 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 132.7 | 63.38 | 103.05 | 17.921 | 124.3 | 74368.9 / 4.19 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.7 | 21.06 | 27.1 | 18.631 | 179.8 | 86456.1 / 3.32 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.1 | 22.12 | 62.16 | 13.213 | 193.5 | 79498.1 / 3.32 | - | - | - | - | - |
| `honk_vmess` | 88.2 | 45.59 | 61.84 | 20.198 | 142.8 | 82429.7 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 149.3 | 65.55 | 105.34 | 16.896 | 116.9 | 76320.5 / 3.95 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 132.8 | 61.88 | 93.47 | 16.673 | 120.1 | 72653.1 / 4.16 | - | - | - | - | - |
| `honk_anytls` | 85.8 | 46.53 | 67.53 | 23.717 | 157.3 | 87412.8 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 148.2 | 66.75 | 94.54 | 19.333 | 143.3 | 72421.2 / 4.22 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 145.9 | 63.49 | 85.56 | 19.109 | 146.9 | 68833.0 / 4.47 | - | - | - | - | - |
| `honk_tuic` | 84.7 | 46.14 | 85.51 | 5.505 | 106.6 | 79315.7 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 135.3 | 67.88 | 113.18 | 3.691 | 128.2 | 68225.6 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 135.7 | 65.25 | 99.91 | 3.522 | 127.1 | 65864.1 / 3.93 | - | - | - | - | - |
| `honk_naive` | 92.6 | 47.78 | 67.24 | 15.186 | 125.8 | 89647.4 / 2.67 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 86.3 | 46.45 | 55.0 | 14.626 | 157.7 | 85995.3 / 3.08 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 86.7 | 46.71 | 132.22 | 4.542 | 70.5 | 75473.6 / 3.49 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 133.86G / 187.4k / 57.7M | 63.10G / 119.9k / 114.5M | 61.93G / 111.0k / 85.9M | 63.25G / 123.5k / 19.4M | 54.44G / 121.5k / 48.1M |
| **VLESS+TLS** | 28.65G / 87.8k / 59.4M | 17.84G / 77.5k / 107.3M | 16.82G / 73.4k / 101.2M | 17.86G / 86.2k / 26.6M | 13.20G / 79.8k / 60.0M |
| **VLESS+Vision** | 29.03G / 88.0k / 60.1M | 17.66G / 76.6k / 111.4M | 17.72G / 74.2k / 104.5M | 18.21G / 84.9k / 26.8M | 14.13G / 79.7k / 59.9M |
| **SS AEAD** | 31.78G / 86.7k / 55.6M | 18.53G / 79.1k / 87.5M | 18.44G / 74.9k / 81.0M | 28.53G / 85.6k / 22.2M | 18.89G / 79.5k / 58.4M |
| **SS-2022** | 28.89G / 84.7k / 68.4M | 19.54G / 77.8k / 92.2M | 20.00G / 74.1k / 81.5M | 32.45G / 85.6k / 23.4M | 18.64G / 79.4k / 58.4M |
| **Snell v6** | 22.10G / 64.2k / 61.3M | 15.34G / 59.1k / 86.9M | 14.89G / 56.6k / 77.6M | 20.04G / 59.8k / 23.5M | 13.56G / 56.3k / 58.0M |
| **Hysteria2** | 5.96G / 75.3k / 80.9M | 3.53G / 66.3k / 111.4M | 3.46G / 65.8k / 102.0M | 3.40G / 75.8k / 44.3M | 3.04G / 67.7k / 78.8M |
| **Trojan+TLS** | 30.99G / 88.4k / 57.9M | 18.49G / 79.5k / 108.4M | 17.92G / 74.4k / 103.0M | 18.63G / 86.5k / 27.1M | 13.21G / 79.5k / 62.2M |
| **VMess** | 20.20G / 82.4k / 61.8M | 16.90G / 76.3k / 105.3M | 16.67G / 72.7k / 93.5M | - | - |
| **AnyTLS** | 23.72G / 87.4k / 67.5M | 19.33G / 72.4k / 94.5M | 19.11G / 68.8k / 85.6M | - | - |
| **TUIC** | 5.50G / 79.3k / 85.5M | 3.69G / 68.2k / 113.2M | 3.52G / 65.9k / 99.9M | - | - |
| **Naive** | 15.19G / 89.6k / 67.2M | - | - | - | - |
| **TrustTunnel H2** | 14.63G / 86.0k / 55.0M | - | - | - | - |
| **TrustTunnel H3** | 4.54G / 75.5k / 132.2M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +112.1% (honk better) | +56.3% (honk better) | -49.6% (honk better) |
| Direct (honk eBPF vs honk TUN) | +148.9% (honk better) | +50.8% (honk better) | -36.9% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +2.2% (honk better) | +7.3% (honk better) | +121.1% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -13.2% (sing-box better) | +11.9% (honk better) | +6.3% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +5.2% (honk better) | +13.6% (honk better) | -48.2% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +182.2% (honk better) | +63.6% (honk better) | -61.0% (honk better) |
| Direct (honk TUN vs concord TUN system) | -1.2% (concord better) | +2.3% (honk better) | +89.9% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +116.1% (honk better) | +68.8% (honk better) | -32.9% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +60.6% (honk better) | +13.2% (honk better) | -44.7% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +70.3% (honk better) | +19.6% (honk better) | -41.3% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +64.4% (honk better) | +14.9% (honk better) | -46.0% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +63.8% (honk better) | +18.6% (honk better) | -42.5% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +71.5% (honk better) | +9.6% (honk better) | -36.4% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +72.3% (honk better) | +15.8% (honk better) | -31.3% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +47.8% (honk better) | +8.8% (honk better) | -25.8% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +44.5% (honk better) | +14.3% (honk better) | -16.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +44.0% (honk better) | +8.7% (honk better) | -29.5% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +48.5% (honk better) | +13.4% (honk better) | -21.1% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +69.0% (honk better) | +13.6% (honk better) | -27.4% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +72.2% (honk better) | +14.5% (honk better) | -20.7% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +111.6% (honk better) | +51.7% (honk better) | +197.6% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +145.9% (honk better) | +54.3% (honk better) | +19.9% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +60.4% (honk better) | +1.9% (honk better) | +122.8% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +117.0% (honk better) | +10.1% (honk better) | -1.0% (honk better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +59.4% (honk better) | +3.6% (honk better) | +124.2% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +105.4% (honk better) | +10.5% (honk better) | +0.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +11.4% (honk better) | +1.2% (honk better) | +150.6% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +68.2% (honk better) | +9.0% (honk better) | -4.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -11.0% (concord better) | -1.1% (concord better) | +192.4% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +55.0% (honk better) | +6.6% (honk better) | +17.2% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +10.3% (honk better) | +7.4% (honk better) | +160.3% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +63.0% (honk better) | +14.1% (honk better) | +5.7% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +75.0% (honk better) | -0.7% (concord better) | +82.6% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +96.0% (honk better) | +11.3% (honk better) | +2.7% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 168
  bar [133.86, 53.776, 65.159, 64.659, 63.097, 61.933, 19.056, 63.252, 54.437, 28.648, 17.842, 16.819, 17.859, 13.199, 29.033, 17.655, 17.722, 18.209, 14.133, 31.782, 18.531, 18.443, 28.529, 18.893, 28.895, 19.544, 19.996, 32.454, 18.641, 22.101, 15.344, 14.886, 20.038, 13.562, 5.959, 3.527, 3.461, 3.405, 3.04, 30.991, 18.491, 17.921, 18.631, 13.213, 20.198, 16.896, 16.673, 23.717, 19.333, 19.109, 5.505, 3.691, 3.522, 15.186, 14.626, 4.542]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 292
  bar [57.67, 91.33, 44.52, 42.84, 114.53, 85.92, 234.3, 19.38, 48.1, 59.36, 107.29, 101.2, 26.64, 59.97, 60.1, 111.39, 104.52, 26.81, 59.86, 55.63, 87.53, 81.02, 22.2, 58.37, 68.41, 92.18, 81.45, 23.4, 58.39, 61.27, 86.91, 77.63, 23.54, 57.96, 80.87, 111.43, 102.04, 44.3, 78.77, 57.9, 108.41, 103.05, 27.1, 62.16, 61.84, 105.34, 93.47, 67.53, 94.54, 85.56, 85.51, 113.18, 99.91, 67.24, 55.0, 132.22]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 224855
  bar [187379.3, 124236.6, 126120.6, 132611.5, 119875.5, 110976.9, 75944.4, 123536.4, 121461.7, 87773.9, 77509.2, 73380.9, 86161.9, 79757.1, 88029.3, 76624.8, 74197.2, 84933.8, 79681.6, 86678.5, 79113.3, 74861.3, 85638.0, 79506.7, 84700.1, 77821.9, 74134.4, 85627.0, 79430.5, 64181.8, 59060.1, 56618.1, 59773.6, 56271.1, 75343.5, 66327.9, 65786.2, 75846.1, 67702.8, 88444.8, 79462.0, 74368.9, 86456.1, 79498.1, 82429.7, 76320.5, 72653.1, 87412.8, 72421.2, 68833.0, 79315.7, 68225.6, 65864.1, 89647.4, 85995.3, 75473.6]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 38598 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 49, `ns_proxy.Tcp.RetransSegs` 8 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1859, `ns_proxy.Tcp.RetransSegs` 38564, `ns_upstream.TcpExt.PruneCalled` 2 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 92 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 856, `ns_proxy.Tcp.RetransSegs` 46054, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1973, `ns_proxy.Tcp.RetransSegs` 26 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 835, `ns_proxy.Tcp.RetransSegs` 3400 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1017, `ns_proxy.Tcp.RetransSegs` 15508, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 405 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1394 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 277 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1128, `ns_proxy.Tcp.RetransSegs` 35063 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 45 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6124, `ns_proxy.Tcp.RetransSegs` 952, `ns_upstream.Tcp.RetransSegs` 18 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 362 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6459, `ns_proxy.Tcp.RetransSegs` 1600, `ns_upstream.Tcp.RetransSegs` 6476, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6, `ns_upstream.Tcp.RetransSegs` 375 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2769, `ns_proxy.Tcp.RetransSegs` 1481, `ns_upstream.Tcp.RetransSegs` 4441, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4432, `ns_proxy.Tcp.RetransSegs` 157, `ns_upstream.Tcp.RetransSegs` 29 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2481, `ns_proxy.Tcp.RetransSegs` 75, `ns_upstream.Tcp.RetransSegs` 25 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5916, `ns_proxy.Tcp.RetransSegs` 1284, `ns_upstream.Tcp.RetransSegs` 29 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 233 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7133, `ns_proxy.Tcp.RetransSegs` 4450, `ns_upstream.Tcp.RetransSegs` 5925 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 412 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3149, `ns_proxy.Tcp.RetransSegs` 1413, `ns_upstream.Tcp.RetransSegs` 4396, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3101, `ns_proxy.Tcp.RetransSegs` 158, `ns_upstream.Tcp.RetransSegs` 45 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 767 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2404, `ns_proxy.Tcp.RetransSegs` 61, `ns_upstream.Tcp.RetransSegs` 81 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 15 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6334, `ns_proxy.Tcp.RetransSegs` 866, `ns_upstream.Tcp.RetransSegs` 39 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 250 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3198, `ns_proxy.Tcp.RetransSegs` 1435, `ns_upstream.Tcp.RetransSegs` 6732, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 202 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1911, `ns_proxy.Tcp.RetransSegs` 999, `ns_upstream.Tcp.RetransSegs` 7898 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 51 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4907, `ns_proxy.Tcp.RetransSegs` 524, `ns_upstream.Tcp.RetransSegs` 36 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 52 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8700, `ns_proxy.Tcp.RetransSegs` 53, `ns_upstream.Tcp.RetransSegs` 105 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 48 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5623, `ns_proxy.Tcp.RetransSegs` 1203, `ns_upstream.Tcp.RetransSegs` 23 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6938, `ns_proxy.Tcp.RetransSegs` 2439, `ns_upstream.Tcp.RetransSegs` 3351 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3559, `ns_proxy.Tcp.RetransSegs` 1978, `ns_upstream.Tcp.RetransSegs` 3075, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6275, `ns_proxy.Tcp.RetransSegs` 1301, `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3767, `ns_proxy.Tcp.RetransSegs` 94, `ns_upstream.Tcp.RetransSegs` 49 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 16 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4779, `ns_proxy.Tcp.RetransSegs` 1745, `ns_upstream.Tcp.RetransSegs` 11 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 15 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6109, `ns_proxy.Tcp.RetransSegs` 270, `ns_upstream.Tcp.RetransSegs` 48 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 12, `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3430, `ns_proxy.Tcp.RetransSegs` 362, `ns_upstream.Tcp.RetransSegs` 55 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 4 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3708, `ns_proxy.Tcp.RetransSegs` 1217, `ns_upstream.Tcp.RetransSegs` 7 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4866, `ns_proxy.Tcp.RetransSegs` 134, `ns_upstream.Tcp.RetransSegs` 33 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 248, `ns_upstream.Tcp.RetransSegs` 4 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3937 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 23 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 441, `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1612 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 669, `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 8 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5965, `ns_proxy.Tcp.RetransSegs` 1347, `ns_upstream.Tcp.RetransSegs` 21 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 785 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6951, `ns_proxy.Tcp.RetransSegs` 2828, `ns_upstream.Tcp.RetransSegs` 7291 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 96, `ns_upstream.Tcp.RetransSegs` 715 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3267, `ns_proxy.Tcp.RetransSegs` 1965, `ns_upstream.Tcp.RetransSegs` 6350 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 32 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4450, `ns_proxy.Tcp.RetransSegs` 177, `ns_upstream.Tcp.RetransSegs` 18 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2919, `ns_proxy.Tcp.RetransSegs` 68, `ns_upstream.Tcp.RetransSegs` 34 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 333 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3629, `ns_proxy.Tcp.RetransSegs` 482, `ns_upstream.Tcp.RetransSegs` 370, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 362 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6972, `ns_proxy.Tcp.RetransSegs` 1345, `ns_upstream.Tcp.RetransSegs` 6459 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 322 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3023, `ns_proxy.Tcp.RetransSegs` 1745, `ns_upstream.Tcp.RetransSegs` 7705, `ns_upstream.TcpExt.PruneCalled` 3 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4834, `ns_proxy.Tcp.RetransSegs` 758, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 16, `ns_upstream.Tcp.RetransSegs` 3 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7489, `ns_proxy.Tcp.RetransSegs` 1310, `ns_upstream.Tcp.RetransSegs` 406 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3291, `ns_proxy.Tcp.RetransSegs` 2598, `ns_upstream.Tcp.RetransSegs` 547 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 98, `ns_upstream.Tcp.RetransSegs` 451 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3976 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `singbox_tun_go_tuic` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `honk_naive` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 213 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 416, `ns_upstream.Tcp.RetransSegs` 2 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 35 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2434, `ns_upstream.Tcp.RetransSegs` 23 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 761 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4701, `ns_upstream.Tcp.RetransSegs` 24 |
